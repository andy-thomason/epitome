"""Translates AMD's pseudocode for CDNA4 instructions into LLVM IR bodies.

The pseudocode is from the CDNA4 instruction set architecture reference
(`pseudocode_gfx950.py` extracts it). This module reads it with a parser of
its own and writes IR over a few intrinsics that say where an instruction's
operands are; an emulator (`epitome-emu`) implements those.

An instruction that uses something not translated raises `Unsupported` with
the reason, and is left as it was (assembly only), so what a description
cannot yet say is counted, not guessed.

The result is a pure function in the style of the CPU descriptions: the
operands arrive as values, fetched beforehand, and the body returns what it
computes.

    define { i32, i1 } @S_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {
      %t = add i64 ...
      ret { i32, i1 } %r              ; D0, SCC
    }

and each assembler entry says where its operands are fetched from and its
results go, by name, in the order of the function's parameters and results:

    "sem"="S_ADD_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc"

(`lit` for a literal; `scc`, `pc`, `exec`, `vcc`, `m0` for the wave's state.)
A parameter's name says how its value extends: `S0_u32` is a 32-bit unsigned
source, `S0_i64` a signed 64-bit one (an inline constant or literal is
sign-extended to it).
"""

import re

SREG = {"SCC": 0, "PC": 1, "EXEC": 2, "VCC": 3, "M0": 4}


class Unsupported(Exception):
    pass


# ---------------------------------------------------------------------------
# Tokens

TOKEN = re.compile(
    r"""\s*(?:
    (?P<comment>//[^\n]*)
  | (?P<sized>\d+'(?:0x[0-9A-Fa-f]+|\d+)[UIFB]*(?:LL|L)?)
  | (?P<cast>\d+'[UIFB](?=\())
  | (?P<bare>\d+'[UIB](?![A-Za-z0-9(]))
  | (?P<float>\d+\.\d+[FL]*)
  | (?P<hex>0x[0-9A-Fa-f]+(?:ULL|LL|UL|U|L)?)
  | (?P<num>\d+(?:ULL|LL|UL|U|L)?)
  | (?P<id>[A-Za-z_][A-Za-z_0-9]*)
  | (?P<op><<=|>>=|<>|\+:|\+=|-=|\|=|&=|\^=|\*=|==|!=|<=|>=|<<|>>|&&|\|\||[-+*/%&|^~!<>=?:;.,()\[\]{}])
    )""",
    re.X,
)

KEYWORDS = {"if", "then", "elsif", "else", "endif", "for", "in", "do", "endfor", "declare"}


def tokenize(src):
    out, i = [], 0
    src = src.strip()
    while i < len(src):
        m = TOKEN.match(src, i)
        if not m or m.end() == i:
            raise Unsupported(f"cannot read {src[i:i + 12]!r}")
        i = m.end()
        kind = m.lastgroup
        if kind == "comment":
            continue
        out.append((kind, m.group(kind)))
    return out


# ---------------------------------------------------------------------------
# Types and values

class Ty:
    """A width and how it extends: kind u (unsigned or bits), i (signed)."""

    def __init__(self, bits, signed=False):
        self.bits, self.signed = bits, signed

    def __repr__(self):
        return f"{'i' if self.signed else 'u'}{self.bits}"

    def ir(self):
        return f"i{self.bits}"


BOOL = Ty(1)
TYPES = {"u": False, "i": True, "b": False}


def type_of(suffix):
    """`u32`, `i64`, `b16` and the like."""
    m = re.fullmatch(r"([uib])(\d+)", suffix)
    if not m:
        raise Unsupported(f"type {suffix}")
    return Ty(int(m.group(2)), m.group(1) == "i")


class V:
    """An IR value and its type; `src` says where it came from, for `.type`."""

    def __init__(self, name, ty, src=None):
        self.name, self.ty, self.src = name, ty, src




STATE_TY = {"SCC": Ty(1), "PC": Ty(64), "EXEC": Ty(64), "VCC": Ty(64), "M0": Ty(32)}
STATE_ORDER = ["SCC", "PC", "EXEC", "VCC", "M0"]


class Var:
    """A variable of the pseudocode, and the wave's state it reads and writes:
    a value, or where one is kept when the code has control flow."""

    def __init__(self, tr, name, ty, init=None):
        self.tr, self.name, self.ty = tr, name, ty
        self.written = False
        self.init = init
        self.cur = None
        self.ptr = None
        if tr.alloca_mode:
            self.ptr = f"%v.{name}"
            tr.allocas.append(f"  {self.ptr} = alloca {ty.ir()}")
            if init is not None:
                tr.prologue.append(f"  store {ty.ir()} {init.name}, ptr {self.ptr}")
        else:
            self.cur = init

    def get(self):
        if self.ptr:
            return V(self.tr.op("load", f"{self.ty.ir()}, ptr {self.ptr}"), self.ty)
        if self.cur is None:
            raise Unsupported(f"{self.name} read before it is set")
        return self.cur

    def set(self, v):
        v = self.tr.conv(v, self.ty)
        self.written = True
        if self.ptr:
            self.tr.emit(f"store {self.ty.ir()} {v.name}, ptr {self.ptr}")
        else:
            self.cur = V(v.name, self.ty)


class Translator:
    def __init__(self, roles, alias, alloca_mode):
        self.roles = roles  # the sources and destination the encoding has
        self.alias = alias
        self.alloca_mode = alloca_mode
        self.lines, self.allocas, self.prologue = [], [], []
        self.params = []  # (ir name, ir type, key)
        self.vars = {}
        self.hints = {}
        self.covered = set()
        self.declared = {}
        self.sources = {}
        self.loops = []
        self.depth = 0
        self.n = 0

    # -- emission

    def tmp(self):
        self.n += 1
        return f"%t{self.n}"

    def emit(self, s):
        self.lines.append("  " + s)

    def label(self, name):
        self.lines.append(f"{name}:")

    def new_label(self, base):
        self.n += 1
        return f"{base}{self.n}"

    def op(self, instr, ty, *args):
        t = self.tmp()
        self.emit(f"{t} = {instr} {ty} {', '.join(args)}")
        return t

    # -- conversions

    def conv(self, v, ty):
        """`v` as `ty`, extending by v's own signedness."""
        if v.ty.bits == ty.bits:
            return V(v.name, ty)
        if v.ty.bits > ty.bits:
            return V(self.op("trunc", f"{v.ty.ir()} {v.name} to {ty.ir()}"), ty)
        how = "sext" if v.ty.signed and v.ty.bits > 1 else "zext"
        return V(self.op(how, f"{v.ty.ir()} {v.name} to {ty.ir()}"), ty)

    def unify(self, a, b):
        bits = max(a.ty.bits, b.ty.bits)
        if a.ty.bits == b.ty.bits:
            signed = a.ty.signed and b.ty.signed
        else:
            signed = (a if a.ty.bits > b.ty.bits else b).ty.signed
        ty = Ty(bits, signed)
        return self.conv(a, ty), self.conv(b, ty), ty

    def truth(self, v):
        if v.ty.bits == 1:
            return v
        return V(self.op("icmp ne", f"{v.ty.ir()} {v.name}, 0"), BOOL)

    # -- operands, state and variables

    def param(self, name, ty, key):
        for n, t, k in self.params:
            if n == name:
                return V(f"%{name}", ty)
        self.params.append((name, ty.ir(), key))
        return V(f"%{name}", ty)

    def source(self, role, ty):
        role = self.alias.get(role, role)
        if role not in self.roles:
            raise Unsupported(f"operand {role}")
        if role.startswith("SIMM"):
            bits = 16 if role == "SIMM16" else 32
            return self.conv(self.param(role, Ty(bits, True), role), ty)
        want = Ty(ty.bits if ty.bits in (32, 64) else 32, ty.signed)
        name = f"{role}_{'i' if want.signed else 'u'}{want.bits}"
        return self.conv(self.param(name, want, role), ty)

    def var_init(self, name, ty, key, first_is_write):
        """A variable the wave holds (D0 and the state): its initial value is
        a parameter if it is read before it is set, or set conditionally."""
        if first_is_write and self.depth == 0:
            return None
        return self.param(key if key == "D0" else key.lower(), ty, key)

    def state(self, name, first_is_write=False):
        if name not in self.vars:
            ty = STATE_TY[name]
            self.vars[name] = Var(self, name, ty, self.var_init(name, ty, name, first_is_write))
        return self.vars[name]

    def dest(self, ty, first_is_write=False):
        v = self.vars.get("D0")
        if v is None:
            self.vars["D0"] = v = Var(self, "D0", ty, self.var_init("D0", ty, "D0", first_is_write))
        elif v.ty.bits != ty.bits:
            raise Unsupported("D0 at two widths")
        return v

    def local(self, name, ty=None):
        v = self.vars.get(name)
        if v is None:
            if ty is None:
                raise Unsupported(f"variable {name}")
            v = self.vars[name] = Var(self, name, ty, None)
        return v

    # -- parsing

    def run(self, code):
        self.toks = tokenize(code)
        self.pos = 0
        while self.pos < len(self.toks):
            self.statement()
        return self.finish()

    def finish(self):
        outs = []
        d0 = self.vars.get("D0")
        if d0 is not None and d0.written:
            outs.append(("D0", d0))
        vb = self.vars.get("VCCBIT")
        if vb is not None and vb.written:
            outs.append(("VCCBIT", vb))
        for s in STATE_ORDER:
            v = self.vars.get(s)
            if v is not None and v.written:
                outs.append((s, v))
        values = [(k, v.get()) for k, v in outs]
        if not outs:
            self.emit("ret void")
            return "void", [], []
        agg = "{ " + ", ".join(v.ty.ir() for _, v in values) + " }"
        acc = "undef"
        for i, (k, v) in enumerate(values):
            acc = self.op("insertvalue", f"{agg} {acc}, {v.ty.ir()} {v.name}, {i}")
        self.emit(f"ret {agg} {acc}")
        return agg, [k for k, _ in outs], values

    def peek(self, k=0):
        return self.toks[self.pos + k] if self.pos + k < len(self.toks) else (None, None)

    def take(self, text=None):
        k, t = self.peek()
        if k is None or (text is not None and t != text):
            raise Unsupported(f"expected {text!r}, found {t!r}")
        self.pos += 1
        return t

    def accept(self, text):
        if self.peek()[1] == text:
            self.pos += 1
            return True
        return False

    def statement(self):
        while self.accept(";"):
            pass
        k, t = self.peek()
        if k is None:
            return
        if t == "if":
            return self.if_statement()
        if t == "for":
            return self.for_statement()
        if t == "break":
            self.take()
            if not self.loops:
                raise Unsupported("break outside a loop")
            self.emit(f"br label %{self.loops[-1]}")
            self.label(self.new_label("after"))
            return
        if t == "declare":
            self.take()
            name = self.take()
            self.take(":")
            # (Only the type is kept: a loop counter is an i32 whatever it is declared as.)
            self.declared[name] = self.declared_type()
            return
        self.assignment()

    def declared_type(self):
        k, t = self.peek()
        if k == "sized":
            self.take()
            m = re.match(r"(\d+)'.*?([UI])", t)
            return Ty(int(m.group(1)), "I" in t)
        if k == "bare":
            self.take()
            m = re.match(r"(\d+)'([UIB])", t)
            return Ty(int(m.group(1)), m.group(2) == "I")
        self.take()
        return Ty(32)

    def block_until(self, *stops):
        self.depth += 1
        while self.peek()[1] not in stops:
            if self.peek()[0] is None:
                raise Unsupported("unterminated block")
            self.statement()
        self.depth -= 1

    def if_statement(self):
        self.take("if")
        if not self.alloca_mode:
            return self.if_converted()
        end = self.new_label("endif")
        while True:
            c = self.truth(self.expr())
            self.take("then")
            yes, no = self.new_label("then"), self.new_label("else")
            self.emit(f"br i1 {c.name}, label %{yes}, label %{no}")
            self.label(yes)
            self.block_until("elsif", "else", "endif")
            self.emit(f"br label %{end}")
            self.label(no)
            if self.accept("elsif"):
                continue
            if self.accept("else"):
                self.block_until("endif")
            break
        self.take("endif")
        self.emit(f"br label %{end}")
        self.label(end)

    def snapshot(self):
        return {n: v.cur for n, v in self.vars.items()}

    def restore(self, snap):
        for n, v in self.vars.items():
            # (A variable made inside an arm goes back to its initial value.)
            v.cur = snap[n] if n in snap else v.init

    def if_converted(self):
        """`if c then A else B endif` as straight-line code: both arms are run
        and each variable either arm sets is chosen by `select`. (After
        `if` or `elsif` has been read.)"""
        c = self.truth(self.expr())
        self.take("then")
        before = self.snapshot()
        self.block_until("elsif", "else", "endif")
        after_a = self.snapshot()
        self.restore(before)
        if self.accept("elsif"):
            self.if_converted()  # takes the `endif`
            after_b = self.snapshot()
        else:
            if self.accept("else"):
                self.block_until("endif")
            self.take("endif")
            after_b = self.snapshot()
        for n, v in self.vars.items():
            base = before.get(n, v.init)
            a, b = after_a.get(n, base), after_b.get(n, base)
            if a is None or b is None:
                v.cur = a or b
            elif a.name == b.name:
                v.cur = a
            else:
                v.cur = V(self.op("select", f"i1 {c.name}, {v.ty.ir()} {a.name}, {v.ty.ir()} {b.name}"), v.ty)

    def for_statement(self):
        self.take("for")
        name = self.take()
        self.take("in")
        lo = self.conv(self.expr(), Ty(32, True))
        self.take(":")
        hi = self.conv(self.expr(), Ty(32, True))
        self.take("do")
        i = self.local(name, Ty(32, True))
        i.set(lo)
        head, body, done = self.new_label("for"), self.new_label("body"), self.new_label("done")
        self.emit(f"br label %{head}")
        self.label(head)
        c = self.op("icmp sle", f"i32 {i.get().name}, {hi.name}")
        self.emit(f"br i1 {c}, label %{body}, label %{done}")
        self.label(body)
        self.loops.append(done)
        self.block_until("endfor")
        self.loops.pop()
        self.take("endfor")
        n = self.op("add", f"i32 {i.get().name}, 1")
        i.set(V(n, Ty(32, True)))
        self.emit(f"br label %{head}")
        self.label(done)

    def assignment(self):
        start = self.pos
        name = self.take()
        if name == "MEM" and self.peek()[1] == "[":
            self.take("[")
            addr = self.expr()
            self.take("]")
            self.take(".")
            ty = type_of(self.take())
            self.take("=")
            v = self.conv(self.expr(), ty)
            a = self.conv(addr, Ty(64))
            p = self.op("inttoptr", f"i64 {a.name} to ptr")
            self.emit(f"store {ty.ir()} {v.name}, ptr {p}")
            return
        if self.peek()[1] == "(":
            self.pos = start
            self.expr()
            return
        ty = None
        if self.accept("."):
            ty = type_of(self.take())
        bitsel = None
        if self.peek()[1] == "[" and self.peek(1)[1] == "laneId" and self.peek(2)[1] == "]":
            self.pos += 3
            bitsel = ("lane",)
        elif self.peek()[1] == "[":
            self.take("[")
            first = self.expr()
            if self.accept(":"):
                bitsel = ("range", first, self.expr())
            else:
                bitsel = ("bit", first)
            self.take("]")
        op = self.take()
        if op not in ("=", "+=", "-=", "|=", "&=", "^=", "*=", "<<=", ">>="):
            raise Unsupported(f"statement at {name}")
        rhs = self.expr()
        self.store(name, ty, bitsel, op, rhs)

    def dest_ty(self, name, rhs_ty):
        """A destination's width: given by the widest slice written, else by what is assigned."""
        w = self.hints.get(name)
        return Ty(w) if w else Ty(rhs_ty.bits, rhs_ty.signed)

    def target(self, name, ty, rhs_ty, first_is_write):
        """The variable a statement writes."""
        if name in STATE_TY:
            return self.state(name, first_is_write)
        if name in ("D0", "VDATA", "SDATA"):
            return self.dest(ty or self.dest_ty(name, rhs_ty), first_is_write)
        if name in self.alias or name in self.roles or name.startswith("S") and name[1:].isdigit():
            raise Unsupported(f"assignment to {name}")
        return None

    def store(self, name, ty, bitsel, op, rhs):
        if bitsel is not None and bitsel[0] == "lane":
            # One lane's bit of a mask: the body's result is that bit.
            if op != "=" or name not in ("D0", "VCC"):
                raise Unsupported(f"a lane bit of {name}")
            if name == "D0":
                var = self.dest(BOOL, True)
            else:
                var = self.vars.get("VCCBIT") or self.vars.setdefault("VCCBIT", Var(self, "VCCBIT", BOOL, None))
            var.set(self.truth(rhs))
            return
        whole = bitsel is None or (bitsel[0] == "range" and name in self.covered)
        var = self.target(name, ty, rhs.ty, first_is_write=(op == "=" and whole))
        if var is None:
            var = self.vars.get(name)
        if bitsel is not None:
            if var is None:
                if name == "D0" or name in STATE_TY:
                    raise Unsupported(f"bit store to {name}")
                raise Unsupported(f"bit store to {name}")
            if bitsel[0] == "range":
                hi, lo = self.const(bitsel[1]), self.const(bitsel[2])
                if hi < lo or hi >= var.ty.bits:
                    raise Unsupported("slice store out of range")
                vt, width = var.ty, hi - lo + 1
                piece = self.conv(rhs, Ty(width))
                wide = self.conv(V(piece.name, Ty(width)), vt)
                base = var.cur if (not var.ptr and var.cur is not None) else (V("0", vt) if not var.ptr else var.get())
                keep = self.op("and", f"{vt.ir()} {base.name}, {~(((1 << width) - 1) << lo) & ((1 << vt.bits) - 1)}")
                placed = self.op("shl", f"{vt.ir()} {wide.name}, {lo}") if lo else wide.name
                var.set(V(self.op("or", f"{vt.ir()} {keep}, {placed}"), vt))
                return
            if bitsel[0] != "bit":
                raise Unsupported("slice store")
            vt = var.ty
            cur = var.get()
            i = self.conv(bitsel[1], vt)
            one = V(self.op("shl", f"{vt.ir()} 1, {i.name}"), vt)
            inv = self.op("xor", f"{vt.ir()} {one.name}, -1")
            cleared = self.op("and", f"{vt.ir()} {cur.name}, {inv}")
            bit = self.conv(self.truth(rhs), vt)
            placed = self.op("shl", f"{vt.ir()} {bit.name}, {i.name}")
            var.set(V(self.op("or", f"{vt.ir()} {cleared}, {placed}"), vt))
            return
        if op != "=":
            if var is None:
                raise Unsupported(f"{name} used before it is set")
            rhs = self.binary(op[:-1], var.get(), rhs)
        if var is None:
            var = self.local(name, self.declared.get(name) or Ty(rhs.ty.bits, rhs.ty.signed))
        if var.name == "SCC":
            rhs = self.truth(rhs)
        var.set(rhs)

    # -- expressions

    BINOPS = [["||"], ["&&"], ["|"], ["^"], ["&"], ["==", "!=", "<>"], ["<", "<=", ">", ">="], ["<<", ">>"],
              ["+", "-"], ["*", "/", "%"]]

    def expr(self):
        c = self.binary_level(0)
        if self.accept("?"):
            a = self.expr()
            self.take(":")
            b = self.expr()
            c = self.truth(c)
            a, b, ty = self.unify(a, b)
            return V(self.op("select", f"i1 {c.name}, {ty.ir()} {a.name}, {ty.ir()} {b.name}"), ty)
        return c

    def binary_level(self, level):
        if level == len(self.BINOPS):
            return self.unary()
        lhs = self.binary_level(level + 1)
        while self.peek()[1] in self.BINOPS[level] and self.peek()[0] == "op":
            op = self.take()
            lhs = self.binary(op, lhs, self.binary_level(level + 1))
        return lhs

    def binary(self, op, a, b):
        if op in ("&&", "||"):
            a, b = self.truth(a), self.truth(b)
            return V(self.op("and" if op == "&&" else "or", f"i1 {a.name}, {b.name}"), BOOL)
        if op in ("<<", ">>"):
            ty = a.ty
            amount = self.conv(b, ty)
            # A shift by the width or more is poison in IR; hardware masks it.
            masked = self.op("and", f"{ty.ir()} {amount.name}, {ty.bits - 1}") if ty.bits > 1 else amount.name
            how = "shl" if op == "<<" else ("ashr" if ty.signed else "lshr")
            return V(self.op(how, f"{ty.ir()} {a.name}, {masked}"), ty)
        a, b, ty = self.unify(a, b)
        t = ty.ir()
        if op in ("==", "!=", "<>"):
            return V(self.op("icmp eq" if op == "==" else "icmp ne", f"{t} {a.name}, {b.name}"), BOOL)
        if op in ("<", "<=", ">", ">="):
            p = ("s" if ty.signed else "u") + {"<": "lt", "<=": "le", ">": "gt", ">=": "ge"}[op]
            return V(self.op(f"icmp {p}", f"{t} {a.name}, {b.name}"), BOOL)
        if op in "/%":
            raise Unsupported("division")
        ins = {"+": "add", "-": "sub", "*": "mul", "&": "and", "|": "or", "^": "xor"}[op]
        return V(self.op(ins, f"{t} {a.name}, {b.name}"), ty)

    def unary(self):
        k, t = self.peek()
        if t in ("~", "!", "-", "+") and k == "op":
            self.take()
            v = self.unary()
            if t == "~":
                return V(self.op("xor", f"{v.ty.ir()} {v.name}, -1"), v.ty)
            if t == "!":
                v = self.truth(v)
                return V(self.op("xor", f"i1 {v.name}, true"), BOOL)
            if t == "-":
                return V(self.op("sub", f"{v.ty.ir()} 0, {v.name}"), v.ty)
            return v
        return self.postfix()

    def postfix(self):
        v = self.primary()
        while True:
            k, t = self.peek()
            if t == "." and k == "op":
                self.take()
                v = self.conv(v, type_of(self.take()))
            elif t == "[" and k == "op":
                self.take()
                first = self.expr()
                if self.accept(":"):
                    last = self.expr()
                    self.take("]")
                    hi, lo = self.const(first), self.const(last)
                    if hi < lo:
                        raise Unsupported("a reversed bit range")
                    v = self.extract(v, lo, hi - lo + 1)
                elif self.accept("+:"):
                    n = self.expr()
                    self.take("]")
                    v = self.extract_var(v, first, self.const(n))
                else:
                    self.take("]")
                    v = self.extract_var(v, first, 1)
            else:
                return v

    def const(self, v):
        if not re.fullmatch(r"-?\d+", v.name):
            raise Unsupported("a slice bound that is not constant")
        return int(v.name)

    def extract(self, v, lo, width):
        sh = self.op("lshr", f"{v.ty.ir()} {v.name}, {lo}") if lo else v.name
        return V(self.conv(V(sh, Ty(v.ty.bits)), Ty(width)).name, Ty(width))

    def extract_var(self, v, idx, width):
        i = self.conv(idx, Ty(v.ty.bits))
        sh = self.op("lshr", f"{v.ty.ir()} {v.name}, {i.name}")
        return V(self.conv(V(sh, Ty(v.ty.bits)), Ty(width)).name, Ty(width))

    def primary(self):
        k, t = self.peek()
        if k == "sized":
            self.take()
            m = re.fullmatch(r"(\d+)'(0x[0-9A-Fa-f]+|\d+)([UIFB]*)(LL|L)?", t)
            return V(str(int(m.group(2), 0)), Ty(int(m.group(1)), "I" in m.group(3)))
        if k == "cast":
            self.take()
            bits, kind = t.split("'")
            self.take("(")
            v = self.expr()
            self.take(")")
            if kind not in "UI":
                raise Unsupported(f"cast to {kind}")
            ty = Ty(int(bits), kind == "I")
            return V(self.conv(v, ty).name, ty)
        if k in ("num", "hex"):
            self.take()
            m = re.fullmatch(r"(0x[0-9A-Fa-f]+|\d+)(ULL|LL|UL|U|L)?", t)
            suf = m.group(2) or ""
            return V(str(int(m.group(1), 0)), Ty(64 if "LL" in suf else 32, "U" not in suf))
        if k == "float":
            raise Unsupported("floating point")
        if t == "(" and k == "op":
            self.take()
            v = self.expr()
            self.take(")")
            return v
        if t == "{" and k == "op":
            return self.concat()
        if k == "id":
            return self.name_or_call()
        raise Unsupported(f"token {t!r}")

    def concat(self):
        self.take("{")
        parts = []
        while True:
            parts.append(self.expr())
            if not self.accept(","):
                break
        self.take("}")
        total = sum(p.ty.bits for p in parts)
        acc, shift = V("0", Ty(total)), 0
        for p in reversed(parts):
            w = self.conv(V(p.name, Ty(p.ty.bits)), Ty(total))
            sh = self.op("shl", f"i{total} {w.name}, {shift}") if shift else w.name
            acc = V(self.op("or", f"i{total} {acc.name}, {sh}"), Ty(total))
            shift += p.ty.bits
        return acc

    def mem(self):
        self.take("[")
        addr = self.expr()
        self.take("]")
        self.take(".")
        ty = type_of(self.take())
        a = self.conv(addr, Ty(64))
        p = self.op("inttoptr", f"i64 {a.name} to ptr")
        return V(self.op("load", f"{ty.ir()}, ptr {p}"), ty)

    def name_or_call(self):
        name = self.take()
        if self.peek()[1] == "(":
            return self.call(name)
        if name == "MEM":
            return self.mem()
        if name in STATE_TY:
            v = self.state(name).get()
            if name == "SCC":
                return v
            return v
        if name in ("VCCZ", "EXECZ"):
            v = self.state("VCC" if name == "VCCZ" else "EXEC").get()
            z = V(self.op("icmp eq", f"i64 {v.name}, 0"), BOOL)
            if self.peek()[1] == "." and self.peek(1)[0] == "id":
                self.pos += 2
            return z
        if name == "D0":
            ty = Ty(32)
            if self.peek()[1] == "." and self.peek(1)[0] == "id":
                ty = type_of(self.peek(1)[1])
                self.pos += 2
            return self.conv(self.dest(ty).get(), ty)
        if name in self.vars:
            return self.vars[name].get()
        role = self.alias.get(name, name)
        if role in self.roles:
            ty = Ty(self.hints.get(name, 32))
            if self.peek()[1] == "." and self.peek(1)[0] == "id":
                ty = type_of(self.peek(1)[1])
                self.pos += 2
            return self.source(role, ty)
        raise Unsupported(f"name {name}")

    def call(self, name):
        if name in ("CalcGlobalAddr", "CalcScalarGlobalAddr"):
            # The address mode (a 64-bit VGPR pair, or an SGPR pair plus a 32-bit
            # VGPR, and the offset) is fetched beforehand: the body gets the address.
            self.take("(")
            depth = 1
            while depth:
                t = self.take()
                depth += (t == "(") - (t == ")")
            return self.param("ADDR_u64", Ty(64), "ADDR")
        self.take("(")
        args = []
        if self.peek()[1] != ")":
            while True:
                args.append(self.expr())
                if not self.accept(","):
                    break
        self.take(")")
        if name == "signext":
            (v,) = args
            if v.ty.bits >= 64:
                return v
            return V(self.conv(V(v.name, Ty(v.ty.bits, True)), Ty(64, True)).name, Ty(64, True))
        if name == "signext_from_bit":
            v, w = args
            bits = v.ty.bits
            wv = self.conv(w, Ty(bits))
            sh = self.op("sub", f"i{bits} {bits}, {wv.name}")
            left = self.op("shl", f"i{bits} {v.name}, {sh}")
            back = self.op("ashr", f"i{bits} {left}, {sh}")
            zero = self.op("icmp eq", f"i{bits} {wv.name}, 0")
            return V(self.op("select", f"i1 {zero}, i{bits} 0, i{bits} {back}"), Ty(bits, True))
        if name == "bitCount":
            (v,) = args
            t = self.op("call", f"i{v.ty.bits} @llvm.ctpop.i{v.ty.bits}(i{v.ty.bits} {v.name})")
            return self.conv(V(t, Ty(v.ty.bits)), Ty(32))
        raise Unsupported(f"function {name}")


def translate(name, code_lines, roles, alias):
    """The pure function for one instruction: its IR text, the keys of its
    parameters, and the keys of its results."""
    code = "\n".join(code_lines)
    plain = re.sub(r"//[^\n]*", "", code)
    alloca_mode = bool(re.search(r"\b(for|break)\b", plain))
    t = Translator(roles, alias, alloca_mode)
    for n, hi in re.findall(r"\b(VDATA|SDATA|D0)\s*\[\s*(\d+)\s*:\s*\d+\s*\]", plain):
        t.hints[n] = max(t.hints.get(n, 0), int(hi) + 1)
    # A destination written in slices that together cover all its bits needs no initial value.
    for n, w in t.hints.items():
        bits = set()
        for hi, lo in re.findall(rf"\b{n}\s*\[\s*(\d+)\s*:\s*(\d+)\s*\]\s*=(?!=)", plain):
            bits |= set(range(int(lo), int(hi) + 1))
        if bits >= set(range(w)):
            t.covered.add(n)
    ret, outs, _ = t.run(code)
    params = ", ".join(f"{ty} %{n}" for n, ty, _ in t.params)
    body = "\n".join(t.allocas + t.prologue + t.lines)
    text = f"define {ret} @{name}.sem({params}) {{\n{body}\n}}\n"
    return text, [k for _, _, k in t.params], outs


# ---------------------------------------------------------------------------
# Applying it to a generated description

import collections
import json
import sys

ENTRY = re.compile(
    r"^define void @(?P<name>[^(\s]+)\((?P<params>[^)]*)\)(?P<attrs> \"enc\"=.*?) \{\n  ret void\n\}\n",
    re.M,
)
PARAM = re.compile(r'(?P<ty>i\d+|ptr)\s+(?P<attrs>(?:"[^"]*"(?:="[^"]*")?\s+)*)%(?P<name>\w+)')

# Which entry field each pseudocode name is, by encoding. (s_cmpk: the first
# source is the register that is also the destination, the second the immediate. In
# the others, as s_movk, S0 is the immediate: see `apply`.)
ROLE_FIELDS = {
    "SOP1": {"S0": "ssrc0", "D0": "sdst"},
    "SOP2": {"S0": "ssrc0", "S1": "ssrc1", "D0": "sdst"},
    "SOPC": {"S0": "ssrc0", "S1": "ssrc1"},
    "SOPK": {"S0": "sdst", "D0": "sdst", "SIMM16": "simm16"},
    "SOPP": {"SIMM16": "simm16"},
}
# The vector ALU (one lane at a time: the body is the function of one lane's
# values, the executor runs it for each lane EXEC has on): `src0` is the 9-bit
# source (a scalar operand or a VGPR), `vsrc1` and `vdst` are VGPRs. A compare
# writes one bit of VCC a lane (`D0.u64[laneId] = ...`).
ROLE_FIELDS.update({
    "VOP1": {"S0": "src0", "D0": "vdst"},
    "VOP2": {"S0": "src0", "S1": "vsrc1", "D0": "vdst"},
    "VOPC": {"S0": "src0", "S1": "vsrc1", "D0": "vcc"},
})
ROLE_FIELDS["FLAT_GLBL"] = {"D0": "vdst", "VDATA": "data", "ADDR": "gaddr"}
# Scalar memory loads, in the form with an immediate offset (hand_gfx950.py makes it):
# the address is the base register pair plus the offset.
ROLE_FIELDS["SMEM"] = {"D0": "sdata", "ADDR": "smem_addr"}
LANES = {"VOP1", "VOP2", "VOPC", "FLAT_GLBL"}
ALIAS = {"SOPK": {"S1": "SIMM16"}}
PHASE1 = set(ROLE_FIELDS)
STATE_TOKEN = {k: k.lower() for k in STATE_TY}
STATE_TOKEN["VCCBIT"] = "vcc"
STATE_TOKEN["HALT"] = "halt"
# Instructions that do nothing a single emulated wave can see: waiting for memory
# (an emulated load has finished when it returns), delays, priority, cache control, barriers.
NOPS = {"S_NOP", "S_WAITCNT", "S_SLEEP", "S_SETPRIO", "S_BARRIER", "S_ICACHE_INV", "S_DCACHE_INV", "S_DCACHE_WB",
        "S_INCPERFLEVEL", "S_DECPERFLEVEL", "S_TTRACEDATA", "S_SENDMSG", "S_WAKEUP"}


def tokens(keys, enc, lits, params):
    """The field (or `lit`, or state) each key is fetched from or written to."""
    out = []
    for k in keys:
        if k in STATE_TOKEN:
            out.append(STATE_TOKEN[k])
            continue
        field = ROLE_FIELDS[enc].get(k)
        if field is None:
            raise Unsupported(f"{k} in {enc}")
        if k in ("S0", "S1", "S2") and (int(k[1]) in lits or (field not in params and "lit" in params)):
            out.append("lit")
        elif field == "smem_addr" and "offset" not in params:
            raise Unsupported("a register offset")
        elif field in params or field in STATE_TOKEN.values() or field in ("gaddr", "smem_addr"):
            out.append(field)
        else:
            raise Unsupported(f"no operand {field}")
    return out


SEM_FUNCTION = re.compile(r"^define [^\n]*@[\w.]+\.sem\(.*?^\}\n", re.M | re.S)
SEM_ATTRS = re.compile(r' "sem"="[^"]*" "in"="[^"]*" "out"="[^"]*"( "lanes"="1")?')


def strip(text):
    """The text without bodies this module wrote before, so that running it again
    gives the same result."""
    return SEM_ATTRS.sub("", SEM_FUNCTION.sub("", text)).rstrip("\n") + "\n"


def apply(text, pseudo, stats):
    cache, sems = {}, []

    def one(m):
        name = m.group("name")
        parts = name.split(".")
        base, enc = parts[0], parts[1] if len(parts) > 1 else ""
        if enc not in PHASE1:
            stats["not in phase 1"] += 1
            return m.group(0)
        if "label" in parts:
            stats["assembly-only forms taking a label"] += 1
            return m.group(0)
        info = pseudo.get(base)
        key = (base, enc)
        if base == "S_ENDPGM" and key not in cache:
            cache[key] = ("define { i1 } @S_ENDPGM.sem() {\n  %r = insertvalue { i1 } undef, i1 true, 0\n  ret { i1 } %r\n}\n", [], ["HALT"])
            sems.append(cache[key][0])
        elif base in NOPS and key not in cache:
            cache[key] = (f"define void @{base}.sem() {{\n  ret void\n}}\n", [], [])
            sems.append(cache[key][0])
        elif not info or not info["code"]:
            stats["no pseudocode"] += 1
            return m.group(0)
        if key not in cache:
            try:
                cache[key] = translate(base, info["code"], set(ROLE_FIELDS[enc]) | {"S1", "S2"} & set(ROLE_FIELDS[enc]), ALIAS.get(enc, {}))
            except Unsupported as e:
                cache[key] = e
            if not isinstance(cache[key], Unsupported):
                sems.append(cache[key][0])
        res = cache[key]
        if isinstance(res, Unsupported):
            stats[f"unsupported: {res}"] += 1
            return m.group(0)
        _, pkeys, okeys = res
        if enc == "SOPK" and not base.startswith("S_CMPK"):
            pkeys = ["SIMM16" if k == "S0" else k for k in pkeys]
        params = {p.group("name") for p in PARAM.finditer(m.group("params"))}
        lits = {int(x) for x in re.findall(r"lit_(\d)", ".".join(parts))}
        try:
            ins = tokens(pkeys, enc, lits, params)
            outs = tokens(okeys, enc, set(), params)
        except Unsupported as e:
            stats[f"unsupported: {e}"] += 1
            return m.group(0)
        stats["bodies"] += 1
        attrs = m.group("attrs") + f' "sem"="{base}.sem" "in"="{" ".join(ins)}" "out"="{" ".join(outs)}"' + (' "lanes"="1"' if enc in LANES else "")
        return f"define void @{name}({m.group('params')}){attrs} {{\n  ret void\n}}\n"

    out = ENTRY.sub(one, strip(text))
    stats["instructions with a pure body"] += len(sems)
    return out + "\n".join(sems)


if __name__ == "__main__":
    pseudo = json.load(open(sys.argv[1]))
    stats = collections.Counter()
    for path in sys.argv[2:]:
        text = open(path).read()
        open(path, "w").write(apply(text, pseudo, stats))
    for k, v in sorted(stats.items(), key=lambda kv: -kv[1]):
        print(f"{v:6}  {k}")
