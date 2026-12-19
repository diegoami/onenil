"""[designed: T168] The self-test's specs: the identity rule (port and oracle agree) and a deliberate mismatch."""
RULE = "identity"
TASK = "identity"


def states(n, seed):
    return [f"{seed} {i} {(i * 7919 + seed) % 65536}" for i in range(n)]


def oracle(research_root, payloads):
    return list(payloads)


def mismatched_oracle(research_root, payloads):
    out = list(payloads)
    out[len(out) // 2] += " 1"
    return out
