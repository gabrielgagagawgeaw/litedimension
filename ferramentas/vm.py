#!/usr/bin/env python3
"""Liga uma ISO (ou um disco já instalado) numa VM do QEMU, manda comandos pra dentro e tira fotos.
Uso como módulo: from vm import VM.  Uso direto: vm.py ISO PASTA_DAS_FOTOS [bios|uefi]"""
import base64, json, os, shutil, socket, subprocess, sys, tempfile, time

class VM:
    def __init__(s, iso=None, disco=None, uefi=True, ram=3072, tela=(1280, 800), pasta=None, extra=()):
        s.d = pasta or tempfile.mkdtemp(prefix='lite-vm-'); s.iso = iso
        kvm = os.access('/dev/kvm', os.W_OK)
        c = ['qemu-system-x86_64', '-name', 'lite', '-machine', 'q35', '-m', str(ram), '-smp', str(max(2, min(4, os.cpu_count() or 2))),
             '-accel', 'kvm' if kvm else 'tcg,thread=multi,tb-size=1024', '-cpu', 'host' if kvm else 'max',
             '-display', 'none', '-device', f'VGA,vgamem_mb=64,xres={tela[0]},yres={tela[1]}', '-device', 'qemu-xhci', '-device', 'usb-tablet', '-device', 'usb-kbd',
             '-nic', 'user,model=virtio-net-pci', '-audiodev', 'none,id=a', '-device', 'intel-hda', '-device', 'hda-duplex,audiodev=a',
             '-serial', f'file:{s.d}/serial.log', '-qmp', f'unix:{s.d}/qmp,server,nowait', '-device', 'virtio-serial',
             '-chardev', f'socket,path={s.d}/qga,server=on,wait=off,id=qga', '-device', 'virtserialport,chardev=qga,name=org.qemu.guest_agent.0', '-no-reboot']
        if uefi:
            v = f'{s.d}/vars.fd'
            fw = next(p for p in ('/usr/share/OVMF/OVMF_CODE_4M.fd', '/usr/share/edk2/x64/OVMF_CODE.4m.fd', '/usr/share/edk2/ovmf/OVMF_CODE.fd') if os.path.exists(p))
            if not os.path.exists(v): shutil.copy(fw.replace('CODE', 'VARS'), v)
            c += ['-drive', f'if=pflash,format=raw,readonly=on,file={fw}', '-drive', f'if=pflash,format=raw,file={v}']
        if iso: c += ['-drive', f'file={iso},media=cdrom,readonly=on,if=none,id=cd', '-device', 'ide-cd,drive=cd,bootindex=1']
        for i, x in enumerate(disco if isinstance(disco, (list, tuple)) else [disco] if disco else []):
            c += ['-drive', f'file={x},if=none,id=hd{i},cache=unsafe,discard=unmap', '-device', f'virtio-blk-pci,drive=hd{i},bootindex={2 + i}']
        s.p = subprocess.Popen(c + list(extra), start_new_session=True, stdin=subprocess.DEVNULL, stdout=open(f'{s.d}/qemu.log', 'w'), stderr=subprocess.STDOUT); s.t0 = time.time(); s.nq = 0
        s.q = s._liga('qmp'); s.q[1].readline(); s.qmp('qmp_capabilities')
    @classmethod
    def volta(c, pasta):
        """conecta numa VM que outro processo deixou ligada"""
        s = c.__new__(c); s.d = pasta; s.p = None; s.t0 = time.time(); s.nq = int(time.time()); s.q = s._liga('qmp'); s.q[1].readline(); s.qmp('qmp_capabilities'); return s
    def solta(s): s.q[0].close()
    def _liga(s, n):
        for _ in range(100):
            try: k = socket.socket(socket.AF_UNIX); k.connect(f'{s.d}/{n}'); return k, k.makefile('r')
            except OSError: time.sleep(.1)
        raise SystemExit(open(f'{s.d}/qemu.log').read())
    def qmp(s, cmd, **a):
        s.q[0].sendall((json.dumps({'execute': cmd, 'arguments': a} if a else {'execute': cmd}) + '\n').encode())
        while True:
            r = json.loads(s.q[1].readline())
            if 'return' in r or 'error' in r: return r
    def foto(s, nome):
        s.qmp('screendump', filename=nome, format='png'); return nome
    def _agente(s, cmd, espera=10, **a):
        k = socket.socket(socket.AF_UNIX); k.settimeout(espera); k.connect(f'{s.d}/qga')
        try:
            s.nq += 1; k.sendall(b'\xff' + json.dumps({'execute': 'guest-sync-delimited', 'arguments': {'id': s.nq}}).encode() + b'\n'); buf = b''
            while b'\xff' not in buf or b'\n' not in buf.split(b'\xff', 1)[1]: 
                x = k.recv(65536)
                if not x: raise OSError
                buf += x
            k.sendall(json.dumps({'execute': cmd, 'arguments': a}).encode() + b'\n'); buf = b''
            while not buf.endswith(b'\n'): buf += k.recv(1 << 20)
            return json.loads(buf.decode().strip().split('\n')[-1])
        finally: k.close()
    def pronta(s, limite=900):
        while time.time() - s.t0 < limite:
            if s.p and s.p.poll() is not None: raise SystemExit('a VM fechou: ' + open(f'{s.d}/qemu.log').read())
            try: s._agente('guest-ping', 5); return round(time.time() - s.t0)
            except (OSError, ValueError): time.sleep(3)
        return None
    def sh(s, cmd, usuario=None, limite=300):
        """roda um comando lá dentro; com usuario='lite' roda na sessão gráfica dela"""
        if usuario: cmd = f"u=$(id -u {usuario}); p=$(pgrep -u {usuario} -o xfwm4 || pgrep -u {usuario} -o xfce4-session); [ -n \"$p\" ] && export $(tr '\\0' '\\n' </proc/$p/environ | grep -E '^(DISPLAY|XAUTHORITY|DBUS_SESSION_BUS_ADDRESS|XDG_[A-Z_]*|LITE_[A-Z]*|LANG|HOME|GTK_[A-Z_]*)=' | tr '\\n' ' '); export HOME=$(getent passwd {usuario} | cut -d: -f6); cd $HOME; setpriv --reuid={usuario} --regid=$(id -g {usuario}) --init-groups bash -c {json.dumps(cmd).replace('$', chr(92) + '$').replace('`', chr(92) + '`')}"
        r = s._agente('guest-exec', 30, path='/bin/bash', arg=['-c', cmd], **{'capture-output': True}); pid = r['return']['pid']; t = time.time()
        while time.time() - t < limite:
            r = s._agente('guest-exec-status', 30, pid=pid)['return']
            if r['exited']: return r.get('exitcode', -1), base64.b64decode(r.get('out-data', '')).decode(errors='replace') + base64.b64decode(r.get('err-data', '')).decode(errors='replace')
            time.sleep(.5)
        return -1, 'passou do limite de tempo'
    def tecla(s, *k):
        s.qmp('send-key', keys=[{'type': 'qcode', 'data': x} for x in k])
    def mouse(s, x, y, tela=(1280, 800), clica='left'):
        f = lambda v, m: int(v * 32767 / m)
        s.qmp('input-send-event', events=[{'type': 'abs', 'data': {'axis': 'x', 'value': f(x, tela[0])}}, {'type': 'abs', 'data': {'axis': 'y', 'value': f(y, tela[1])}}]); time.sleep(.4)
        if clica:
            for d in (True, False): s.qmp('input-send-event', events=[{'type': 'btn', 'data': {'down': d, 'button': clica}}]); time.sleep(.15)
    def fecha(s):
        try: s.qmp('quit')
        except (OSError, ValueError): pass
        if not s.p: return
        try: s.p.wait(10)
        except subprocess.TimeoutExpired: s.p.kill()

if __name__ == '__main__':
    iso, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True); v = VM(iso, uefi=(sys.argv[3:] or ['uefi'])[0] == 'uefi')
    try:
        t = v.pronta(1500); print('sistema respondeu em', t, 's'); assert t, 'não ligou'
        for _ in range(120):
            if v.sh('pgrep -u lite xfwm4')[0] == 0: break
            time.sleep(4)
        else: raise SystemExit('a mesa não abriu')
        time.sleep(int(os.environ.get('ESPERA', 45))); v.foto(f'{out}/mesa.png')
        for n, c in [('versão', '. /etc/os-release; echo $PRETTY_NAME; uname -r'), ('serviços com erro', 'systemctl --failed --no-legend'), ('memória', "free -m | awk 'NR==2{print \"usada:\",$3,\"MB\"}'"), ('rede', 'nmcli -t -f DEVICE,TYPE,STATE dev; getent hosts archlinux.org | head -1'), ('som', 'pactl info 2>/dev/null | grep -E "Server Name|Default Sink"'), ('vídeo', 'lspci | grep -i vga')]:
            print(f'[{n}]', v.sh(c, 'lite' if n == 'som' else None)[1].strip())
    finally: v.fecha()
