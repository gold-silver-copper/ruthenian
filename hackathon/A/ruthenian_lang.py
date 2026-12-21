"""Rusin-Kod: a runnable pure-ASCII programming language in Ruthenian.

Keywords are grounded Ruthenian words derived from Proto-Slavic:
  dilo    (*dělo)      -> function definition
  pustj   (*pustiti)   -> variable binding (let)
  jesli   (*estь+li)   -> if
  to      (*to)        -> then
  inacze  (*inače)     -> else
  poka    (*poka)      -> while
  konjec  (*konьcь)    -> block end
  vratj   (*vortiti)   -> return
  piszi   (*pьsati)    -> print (imperative of pisatj')
  istina  (*istina)    -> true
  lozz    (*lъžь)      -> false
  i / ili / nje        -> and / or / not

Includes built-in linguistic primitives (`sklonj`, `sprjagaj`, `sczitaj`, `vyvjedi`)
so Ruthenian programs can directly inflect, agree, and derive Ruthenian words.
"""

from __future__ import annotations

import re
from dataclasses import dataclass

import morphology as mo
import phonology as ph

KEYWORDS = {
    "dilo":   {"role": "fn/def",  "psl": "*delo",    "meaning": "deed / function"},
    "pustj":  {"role": "let",     "psl": "*pustiti", "meaning": "let / bind"},
    "jesli":  {"role": "if",      "psl": "*est+li",  "meaning": "if"},
    "to":     {"role": "then",    "psl": "*to",      "meaning": "then"},
    "inacze": {"role": "else",    "psl": "*inache",  "meaning": "otherwise"},
    "poka":   {"role": "while",   "psl": "*poka",    "meaning": "while"},
    "konjec": {"role": "end",     "psl": "*konIcI",  "meaning": "end of block"},
    "vratj":  {"role": "return",  "psl": "*vortiti", "meaning": "return"},
    "piszi":  {"role": "print",   "psl": "*pIsati",  "meaning": "write / print"},
    "istina": {"role": "true",    "psl": "*istina",  "meaning": "truth"},
    "lozz":   {"role": "false",   "psl": "*lUzI",    "meaning": "falsehood"},
    "i":      {"role": "and",     "psl": "*i",       "meaning": "logical and"},
    "ili":    {"role": "or",      "psl": "*ili",     "meaning": "logical or"},
    "nje":    {"role": "not",     "psl": "*ne",      "meaning": "logical not"},
}

_TOK_SPEC = re.compile(
    r"""
    (?P<WS>[ \t\r\n]+)
    |(?P<COMMENT>\#[^\n]*)
    |(?P<STR>"(?:[^"\\]|\\.)*")
    |(?P<NUM>\d+)
    |(?P<OP>==|!=|<=|>=|[+\-*/%()=,<>{}])
    |(?P<ID>[A-Za-z_][A-Za-z0-9_']*)
    """,
    re.VERBOSE,
)


@dataclass(frozen=True)
class Tok:
    kind: str
    val: str


def tokenize(src: str) -> list[Tok]:
    toks: list[Tok] = []
    pos = 0
    while pos < len(src):
        m = _TOK_SPEC.match(src, pos)
        if not m:
            raise SyntaxError(f"Unexpected character at {pos}: {src[pos:pos+12]!r}")
        pos = m.end()
        k = m.lastgroup
        assert k is not None
        if k in ("WS", "COMMENT"):
            continue
        v = m.group(k)
        if k == "ID" and v in KEYWORDS:
            toks.append(Tok(v, v))
        else:
            toks.append(Tok(k, v))
    toks.append(Tok("EOF", ""))
    return toks


class _ReturnSignal(Exception):
    def __init__(self, value: object):
        self.value = value


class Parser:
    def __init__(self, toks: list[Tok]):
        self.toks = toks
        self.i = 0

    def peek(self) -> Tok:
        return self.toks[self.i]

    def eat(self, kind: str | None = None) -> Tok:
        t = self.toks[self.i]
        if kind is not None and t.kind != kind:
            raise SyntaxError(f"Expected {kind}, got {t.kind} ({t.val!r})")
        self.i += 1
        return t

    def parse_program(self) -> list[tuple]:
        stmts = []
        while self.peek().kind != "EOF":
            stmts.append(self.parse_stmt())
        return stmts

    def parse_block(self, stops: tuple[str, ...]) -> list[tuple]:
        stmts = []
        while self.peek().kind not in stops and self.peek().kind != "EOF":
            stmts.append(self.parse_stmt())
        return stmts

    def parse_stmt(self) -> tuple:
        k = self.peek().kind
        if k == "dilo":
            self.eat("dilo")
            name = self.eat("ID").val
            self.eat("OP")  # (
            params = []
            if self.peek().val != ")":
                params.append(self.eat("ID").val)
                while self.peek().val == ",":
                    self.eat("OP")
                    params.append(self.eat("ID").val)
            self.eat("OP")  # )
            body = self.parse_block(("konjec",))
            self.eat("konjec")
            return ("fn", name, params, body)
        if k == "pustj":
            self.eat("pustj")
            name = self.eat("ID").val
            eq = self.eat("OP")
            if eq.val != "=":
                raise SyntaxError("Expected '=' in pustj")
            return ("let", name, self.parse_expr())
        if k == "jesli":
            self.eat("jesli")
            cond = self.parse_expr()
            if self.peek().kind == "to":
                self.eat("to")
            then_b = self.parse_block(("inacze", "konjec"))
            else_b: list[tuple] = []
            if self.peek().kind == "inacze":
                self.eat("inacze")
                else_b = self.parse_block(("konjec",))
            self.eat("konjec")
            return ("if", cond, then_b, else_b)
        if k == "poka":
            self.eat("poka")
            cond = self.parse_expr()
            if self.peek().kind == "to":
                self.eat("to")
            body = self.parse_block(("konjec",))
            self.eat("konjec")
            return ("while", cond, body)
        if k == "vratj":
            self.eat("vratj")
            return ("ret", self.parse_expr())
        if k == "piszi":
            self.eat("piszi")
            return ("print", self.parse_expr())
        if k == "ID" and self.toks[self.i + 1].val == "=":
            name = self.eat("ID").val
            self.eat("OP")
            return ("set", name, self.parse_expr())
        return ("expr", self.parse_expr())

    def parse_expr(self) -> tuple:
        return self.parse_or()

    def parse_or(self) -> tuple:
        node = self.parse_and()
        while self.peek().kind == "ili":
            self.eat("ili")
            node = ("bin", "ili", node, self.parse_and())
        return node

    def parse_and(self) -> tuple:
        node = self.parse_cmp()
        while self.peek().kind == "i":
            self.eat("i")
            node = ("bin", "i", node, self.parse_cmp())
        return node

    def parse_cmp(self) -> tuple:
        node = self.parse_add()
        while self.peek().kind == "OP" and self.peek().val in ("==", "!=", "<", "<=", ">", ">="):
            op = self.eat("OP").val
            node = ("bin", op, node, self.parse_add())
        return node

    def parse_add(self) -> tuple:
        node = self.parse_mul()
        while self.peek().kind == "OP" and self.peek().val in ("+", "-"):
            op = self.eat("OP").val
            node = ("bin", op, node, self.parse_mul())
        return node

    def parse_mul(self) -> tuple:
        node = self.parse_unary()
        while self.peek().kind == "OP" and self.peek().val in ("*", "/", "%"):
            op = self.eat("OP").val
            node = ("bin", op, node, self.parse_unary())
        return node

    def parse_unary(self) -> tuple:
        if self.peek().kind == "nje":
            self.eat("nje")
            return ("un", "nje", self.parse_unary())
        if self.peek().kind == "OP" and self.peek().val == "-":
            self.eat("OP")
            return ("un", "-", self.parse_unary())
        return self.parse_primary()

    def parse_primary(self) -> tuple:
        t = self.peek()
        if t.kind == "NUM":
            self.eat("NUM")
            return ("lit", int(t.val))
        if t.kind == "STR":
            self.eat("STR")
            return ("lit", bytes(t.val[1:-1], "utf-8").decode("unicode_escape"))
        if t.kind == "istina":
            self.eat("istina")
            return ("lit", True)
        if t.kind == "lozz":
            self.eat("lozz")
            return ("lit", False)
        if t.kind == "OP" and t.val == "(":
            self.eat("OP")
            e = self.parse_expr()
            self.eat("OP")
            return e
        if t.kind == "ID":
            name = self.eat("ID").val
            if self.peek().val == "(":
                self.eat("OP")
                args = []
                if self.peek().val != ")":
                    args.append(self.parse_expr())
                    while self.peek().val == ",":
                        self.eat("OP")
                        args.append(self.parse_expr())
                self.eat("OP")
                return ("call", name, args)
            return ("var", name)
        raise SyntaxError(f"Unexpected token {t.kind} ({t.val!r})")


class Interpreter:
    def __init__(self, step_limit: int = 50_000):
        self.step_limit = step_limit
        self.steps = 0
        self.output: list[str] = []
        self.fns: dict[str, tuple[list[str], list[tuple]]] = {}
        self.builtins = {
            "sklonj": lambda w, c, n: mo.noun(str(w), str(c), str(n)),
            "sprjagaj": lambda w, p, n: mo.verb(str(w), str(p), str(n)),
            "sczitaj": lambda k, w: self._count_phrase(int(k), str(w)),
            "vyvjedi": lambda psl: ph.derive_psl(str(psl)).output,
            "stroka": lambda x: str(x),
        }

    @staticmethod
    def _count_phrase(k: int, lemma: str) -> str:
        rd = mo.read_noun(lemma)
        gender = rd.gender if rd else "Masculine"
        anim = rd.animate if rd else False
        case, num = mo.governs(k)
        return f"{mo.numeral(k, 'Nominative', gender, anim)} {mo.noun(lemma, case, num)}"

    def _tick(self) -> None:
        self.steps += 1
        if self.steps > self.step_limit:
            raise RuntimeError("Execution step limit exceeded")

    def run(self, src: str) -> dict[str, object]:
        ast = Parser(tokenize(src)).parse_program()
        env: dict[str, object] = {}
        self._exec_block(ast, env)
        return {
            "ast_nodes": len(ast),
            "steps": self.steps,
            "stdout": list(self.output),
        }

    def _exec_block(self, stmts: list[tuple], env: dict[str, object]) -> None:
        for st in stmts:
            self._tick()
            tag = st[0]
            if tag == "fn":
                self.fns[st[1]] = (st[2], st[3])
            elif tag == "let":
                env[st[1]] = self._eval(st[2], env)
            elif tag == "set":
                env[st[1]] = self._eval(st[2], env)
            elif tag == "if":
                if self._eval(st[1], env):
                    self._exec_block(st[2], env)
                else:
                    self._exec_block(st[3], env)
            elif tag == "while":
                while self._eval(st[1], env):
                    self._tick()
                    self._exec_block(st[2], env)
            elif tag == "ret":
                raise _ReturnSignal(self._eval(st[1], env))
            elif tag == "print":
                val = self._eval(st[1], env)
                if isinstance(val, bool):
                    self.output.append("istina" if val else "lozz")
                else:
                    self.output.append(str(val))
            elif tag == "expr":
                self._eval(st[1], env)

    def _eval(self, node: tuple, env: dict[str, object]) -> object:
        self._tick()
        tag = node[0]
        if tag == "lit":
            return node[1]
        if tag == "var":
            if node[1] in env:
                return env[node[1]]
            raise NameError(f"Unknown variable: {node[1]}")
        if tag == "un":
            v = self._eval(node[2], env)
            return (not bool(v)) if node[1] == "nje" else -int(v)
        if tag == "bin":
            op = node[1]
            if op == "i":
                return bool(self._eval(node[2], env)) and bool(self._eval(node[3], env))
            if op == "ili":
                return bool(self._eval(node[2], env)) or bool(self._eval(node[3], env))
            l, r = self._eval(node[2], env), self._eval(node[3], env)
            if op == "+":
                return (str(l) + str(r)) if isinstance(l, str) or isinstance(r, str) else int(l) + int(r)
            if op == "-":
                return int(l) - int(r)
            if op == "*":
                return int(l) * int(r)
            if op == "/":
                return int(l) // int(r)
            if op == "%":
                return int(l) % int(r)
            if op == "==":
                return l == r
            if op == "!=":
                return l != r
            if op == "<":
                return l < r
            if op == "<=":
                return l <= r
            if op == ">":
                return l > r
            if op == ">=":
                return l >= r
        if tag == "call":
            name, arg_nodes = node[1], node[2]
            args = [self._eval(a, env) for a in arg_nodes]
            if name in self.builtins:
                return self.builtins[name](*args)
            if name in self.fns:
                params, body = self.fns[name]
                if len(params) != len(args):
                    raise TypeError(f"{name}: expected {len(params)} args, got {len(args)}")
                local = dict(zip(params, args))
                try:
                    self._exec_block(body, local)
                except _ReturnSignal as sig:
                    return sig.value
                return 0
            raise NameError(f"Unknown function: {name}")
        raise RuntimeError(f"Bad AST node: {node}")


SHOWCASE_PROGRAM = """\
# Rusin-Kod: pure-ASCII Ruthenian program
# Computes Fibonacci numbers, primes, and Ruthenian dual/plural agreement

dilo fib(n)
  jesli n <= 1 to
    vratj n
  konjec
  vratj fib(n - 1) + fib(n - 2)
konjec

dilo prostoje(n)
  jesli n < 2 to
    vratj lozz
  konjec
  pustj d = 2
  poka d * d <= n to
    jesli n % d == 0 to
      vratj lozz
    konjec
    d = d + 1
  konjec
  vratj istina
konjec

piszi "=== Rusin-Kod: Czisla i Sklonjenije ==="
pustj k = 1
poka k <= 6 to
  pustj f = fib(k)
  piszi "F(" + stroka(k) + ") = " + stroka(f) + " -> " + sczitaj(f, "dom")
  k = k + 1
konjec

piszi "=== Prostyje czisla do 15 ==="
pustj m = 2
poka m <= 15 to
  jesli prostoje(m) to
    piszi stroka(m) + ": " + sczitaj(m, "Drug")
  konjec
  m = m + 1
konjec

piszi "=== Zakony i Sprjazzenije ==="
piszi "dom (gen/abl/loc): " + sklonj("dom", "Genitive", "Singular") + " / " + sklonj("dom", "Ablative", "Singular") + " / " + sklonj("dom", "Locative", "Singular")
piszi "idti (1sg/3du): " + sprjagaj("idti", "First", "Singular") + " / " + sprjagaj("idti", "Third", "Dual")
piszi "jisti (1sg/3pl): " + sprjagaj("jisti", "First", "Singular") + " / " + sprjagaj("jisti", "Third", "Plural")
"""


def run_showcase() -> dict[str, object]:
    interp = Interpreter()
    res = interp.run(SHOWCASE_PROGRAM)
    return {
        "language_name": "Rusin-Kod",
        "description": "Pure-ASCII Ruthenian programming language with built-in morphology and phonology",
        "keywords": KEYWORDS,
        "source": SHOWCASE_PROGRAM,
        "execution": res,
    }
