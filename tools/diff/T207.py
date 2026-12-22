"""[designed: T207; the rule is archaeology's F326 item 5 (`0AB9:B42E`)] A routine of the watched match run through the season machine's admission of the engine's generated code, against the listing run as machine code.

The oracle runs `0AB9:B42E` (the best player of a match, `1B55:0E7A` real) from the committed listing bytes under Unicorn on the `DD02` spec's memory. The port runs the generated routine over a season machine (`week::generated`): the data
segment and the far blocks placed, their pointer cells written, the result copied back. The payload is the `DBC6` spec's; the answer is `DS:D142 .. D195` (the best player, the two managers' words and the 80 score bytes).
"""
import importlib.util
from pathlib import Path

_spec = importlib.util.spec_from_file_location("t174_dbc6_for_t207", Path(__file__).with_name("T174_dbc6.py"))
dbc6 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dbc6)
dd02 = dbc6.dd02

TASK = "T207"
RULE = "week::generated"
# the human clubs taken from another block of the save, for `diff_rules.py --mutate`: no best player would be kept for a manager
MUTATION = ("season/src/week/generated.rs", "(0xDCBA, R::HumanClubs),", "(0xDCBA, R::Dcae),")


def trap_addresses(root):
    return dd02.trap_addresses(root)


def states(n, seed):
    return ["best" + payload[4:] for payload in dbc6.states(n, seed)]


class Machine(dd02.Machine):
    def run(self, v):
        uc, X = self.uc, self.X
        base = v[:-sum(length for _, length in dbc6.EXTRA)]
        ds = dd02.DS * 16
        dd02.Machine.run(self, base, entry=[])          # the memory only
        self.stop = None
        frame = self.hole.to_bytes(2, "little")
        sp = 0xFFF0 - len(frame)
        uc.mem_write(dd02.SS * 16 + sp, frame)
        for reg, val in ((X.UC_X86_REG_SS, dd02.SS), (X.UC_X86_REG_SP, sp), (X.UC_X86_REG_DS, dd02.DS), (X.UC_X86_REG_ES, dd02.DS), (X.UC_X86_REG_CS, 0x0AB9), (X.UC_X86_REG_BP, 0)):
            uc.reg_write(reg, val)
        uc.emu_start(0x0AB9 * 16 + 0xB42E, 0x0AB9 * 16 + self.hole, count=2_000_000)
        if uc.reg_read(X.UC_X86_REG_IP) != self.hole:
            return "cut off at %04X:%04X" % (uc.reg_read(X.UC_X86_REG_CS), uc.reg_read(X.UC_X86_REG_IP))
        return bytes(uc.mem_read(ds + 0xD142, 84)).hex()


_M = {}


def oracle(research_root, payloads):
    key = str(research_root)
    if key not in _M:
        _M[key] = Machine(research_root)
    return [_M[key].run([int(x) for x in p.split()[1:]]) for p in payloads]
