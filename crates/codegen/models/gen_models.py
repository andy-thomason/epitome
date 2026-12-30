#!/usr/bin/env python3
"""Writes x86_64.yaml and znver5.yaml from uops.info's instructions.xml.

Usage: gen_models.py [instructions.xml]

Without a file it downloads the XML (about 140 MB) to the system's temporary
directory, once. Data: A. Abel and J. Reineke, "uops.info: Characterizing
Latency, Throughput, and Port Usage of Instructions on Intel
Microarchitectures", ASPLOS 2019; the site also measures AMD's cores.
"""
import os, sys, tempfile, urllib.request
import xml.etree.ElementTree as ET

URL = 'https://uops.info/instructions.xml'
HERE = os.path.dirname(os.path.abspath(__file__))

# What uops.info does not give: written by hand, not checked against AMD.
HEADER = '''cpu: znver5
dispatch_width: 8     # operations a cycle
retire_width: 8
reorder_buffer: 448
load_latency: 4       # added before an operation with a memory source
fuse_branches: true   # cmp, test and simple arithmetic join a following jcc

ports: [alu0, alu1, alu2, alu3, alu4, alu5, load0, load1, load2, load3, store0, store1,
        fp0, fp1, fp2, fp3, fpst0, fpst1]

# Scheduler queues. The sizes are not measured.
queues:
  - name: int
    size: 88
    ports: [alu0, alu1, alu2, alu3, alu4, alu5]
  - name: mem
    size: 56
    ports: [load0, load1, load2, load3, store0, store1]
  - name: fp
    size: 64
    ports: [fp0, fp1, fp2, fp3, fpst0, fpst1]

load_ports: [load0, load1, load2, load3]
fp_load_ports: [load0, load1]
store_ports: [store0, store1]
'''

# Conditions with more than one name.
CONDITIONS = [['o'], ['no'], ['b', 'c', 'nae'], ['ae', 'nb', 'nc'], ['e', 'z'], ['ne', 'nz'],
              ['be', 'na'], ['a', 'nbe'], ['s'], ['ns'], ['p', 'pe'], ['np', 'po'],
              ['l', 'nge'], ['ge', 'nl'], ['le', 'ng'], ['g', 'nle']]
SUFFIX = {8: 'b', 16: 'w', 32: 'l', 64: 'q'}


def fetch():
    path = os.path.join(tempfile.gettempdir(), 'uops-instructions.xml')
    if not os.path.exists(path):
        print('downloading', URL, 'to', path)
        urllib.request.urlretrieve(URL, path + '.part')
        os.replace(path + '.part', path)
    return path


def kind(o):
    """An operand as epitome-mca names it, or None if not written."""
    t = o.get('type')
    if t in ('mem', 'agen'):
        return 'm'
    if t == 'imm':
        return 'i'
    if t == 'relbr':
        return 'l'
    if t == 'reg':
        first = (o.text or '').split(',')[0]
        if first.startswith(('XMM', 'YMM', 'ZMM')):
            return first[0].lower()
        if first.startswith('MM'):
            return 'mm'
        return 'k' if first.startswith('K') else 'r'
    return None


def names(ins, shown):
    """The AT&T mnemonics an instruction may be written as."""
    base = ins.get('asm').split()[-1].lower()
    for prefix in ('j', 'set', 'cmov'):
        for group in CONDITIONS:
            if base.startswith(prefix) and base[len(prefix):] in group:
                found = [prefix + c for c in group]
                if prefix == 'cmov':
                    found += [n + SUFFIX[int(shown[0].get('width'))] for n in found]
                return found
    widths = [int(o.get('width', 0)) for o in shown if kind(o) in ('r', 'm')]
    vector = any(kind(o) in ('x', 'y', 'z', 'mm', 'k') for o in shown)
    if base in ('movsx', 'movzx') and len(widths) == 2:
        return ['mov' + base[3] + SUFFIX.get(widths[1], '') + SUFFIX.get(widths[0], '')]
    if base == 'movsxd':
        return ['movslq']
    if base.lstrip('v').startswith(('cvt', 'movd', 'movq')):
        return [base] + ([base + SUFFIX[w] for w in widths if w in SUFFIX]
                         if 'cvt' in base else [])
    if vector or not widths or widths[0] not in SUFFIX or base in ('jmp', 'call', 'ret'):
        return [base]
    found = [base + SUFFIX[widths[0]]]
    if base == 'mov' and any(o.get('type') == 'imm' and o.get('width') == '64' for o in shown):
        found.append('movabsq')
    return found


def ports(text):
    """`1*FP01+1*FP45` as a list of port lists, one for each operation."""
    found = []
    for part in text.split('+'):
        count, _, name = part.partition('*')
        if not name.startswith('FP'):
            return None
        use = ['fp%s' % d if d < '4' else 'fpst%d' % (int(d) - 4) for d in name[2:] if d in '012345']
        found += [use] * int(count)
    return found


def timing(ins, arch, shown, name):
    m = arch.find('measurement')
    doc = arch.find('doc')
    index = {o.get('idx'): o for o in ins.findall('operand')}
    latency = 0
    for l in m.findall('latency'):
        source = index.get(l.get('start_op'))
        target = index.get(l.get('target_op'))
        if source is None or target is None or source.get('type') == 'mem' or target.get('type') == 'mem':
            continue
        if source.get('type') == 'agen':
            c = l.get('cycles_addr')
        else:
            c = l.get('cycles') or l.get('max_cycles')
        latency = max(latency, int(c or 0))
    uops = int((doc.get('uops') if doc is not None and (doc.get('uops') or '').isdigit() else None)
               or m.get('uops') or 1)
    kinds = [kind(o) for o in shown]
    vector = any(k in ('x', 'y', 'z', 'mm', 'k') for k in kinds)
    moves = ins.get('category') == 'DATAXFER' and name.lstrip('v').startswith('mov')
    if moves and kinds and kinds[0] == 'm':          # a store
        return 1, [['fpst0', 'fpst1']] if vector else []
    if moves and 'm' in kinds:                       # a load
        return 0, []
    if moves and latency == 0 and 'i' not in kinds:  # eliminated at rename
        return 0, []
    if m.get('ports') and ports(m.get('ports')) is not None:
        return latency, ports(m.get('ports'))
    if ins.get('category') in ('COND_BR', 'UNCOND_BR'):
        return 1, [['alu0', 'alu1', 'alu2']]
    # No ports given: as many as the throughput needs.
    rate = float((doc.get('TP') if doc is not None and doc.get('TP') not in (None, 'NA') else None)
                 or m.get('TP_loop') or m.get('TP_unrolled') or 1)
    limit = 4 if vector else 6
    count = min(limit, max(1, round(uops / rate) if rate > 0 else limit))
    unit = 'fp' if vector else 'alu'
    use = ['%s%d' % (unit, k) for k in range(count)]
    return max(latency, 1), [use] * min(1 if name.startswith('lea') else uops, 16)


def main():
    root = ET.parse(sys.argv[1] if len(sys.argv) > 1 else fetch()).getroot()
    access, times = {}, {}
    for ins in root.iter('instruction'):
        arch = ins.find("architecture[@name='ZEN5']")
        if arch is None or arch.find('measurement') is None:
            continue
        if ins.get('asm').startswith(('LOCK', 'REP')) or ins.get('mask') or ins.get('zeroing'):
            continue
        operands = ins.findall('operand')
        shown = [o for o in operands if o.get('suppressed') != '1' and kind(o)]
        flags = [o for o in operands if o.get('type') == 'flags']
        reads = any(v and 'r' in v for o in flags for k, v in o.attrib.items() if k.startswith('flag_'))
        writes = any(o.get('w') == '1' for o in flags)
        dest = 'read'
        if shown and shown[0].get('w') == '1':
            dest = 'update' if shown[0].get('r') == '1' or shown[0].get('conditionalWrite') else 'write'
        for name in names(ins, shown):
            # lea with a base, an index and a displacement is slower.
            if name.startswith('lea'):
                agen = ins.get('agen', '')
                if agen not in ('B', 'B_I_D8', 'BID8', 'B_IS_D8', 'BISD8'):
                    continue
                if agen != 'B':
                    name = 'lea3' + name[3:]
            form = ' '.join([name] + [kind(o) for o in reversed(shown)])
            if form not in times:
                access[form] = (dest, {(True, True): 'both', (True, False): 'read',
                                       (False, True): 'write'}.get((reads, writes)))
                times[form] = timing(ins, arch, shown, name)

    def listed(forms):
        lines, line = [], '- forms: ['
        for f in sorted(forms):
            if len(line) + len(f) > 96:
                lines.append(line.rstrip())
                line = '          '
            line += f + ', '
        return '\n'.join(lines + [line[:-2] + ']'])

    def groups(table):
        found = {}
        for form, value in table.items():
            found.setdefault(repr(value), (value, []))[1].append(form)
        return [found[k] for k in sorted(found)]

    note = ('# Generated by gen_models.py from https://uops.info/instructions.xml\n'
            '# (%s): do not edit. Data: A. Abel and J. Reineke, "uops.info:\n'
            '# Characterizing Latency, Throughput, and Port Usage of Instructions on\n'
            '# Intel Microarchitectures", ASPLOS 2019.\n' % root.get('date'))
    with open(os.path.join(HERE, 'x86_64.yaml'), 'w') as out:
        out.write(note + '# dest: what happens to the last operand. flags: write, read or both.\n\n')
        for (dest, flags), forms in groups(access):
            out.write(listed(forms) + '\n  dest: %s\n' % dest)
            if flags:
                out.write('  flags: %s\n' % flags)
    with open(os.path.join(HERE, 'znver5.yaml'), 'w') as out:
        out.write(note + '# Latency is the longest from any register input. No ops: done at rename.\n')
        out.write(HEADER + '\ninstructions:\n')
        grouped = {}
        for form, (latency, ops) in times.items():
            grouped.setdefault((latency, repr(ops)), (ops, []))[1].append(form)
        for (latency, _), (ops, forms) in sorted(grouped.items()):
            out.write('  ' + listed(forms).replace('\n', '\n  '))
            out.write('\n    latency: %d\n    ops: [%s]\n' %
                      (latency, ', '.join('[%s]' % ', '.join(o) for o in ops)))
    print(len(times), 'forms')


main()
