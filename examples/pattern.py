"""Wildcard pattern matching (no variable bindings)."""
from itertools import product


def matches(p,w):
    prev=[True]+[False]*len(w)
    for token in p:
        cur=[prev[0] and token=="*"]+[False]*len(w)
        for j,c in enumerate(w,1):
            cur[j]=(prev[j] or cur[j-1]) if token=="*" else prev[j-1] and token in ("?",c)
        prev=cur
    return prev[-1]


def oracle(p,w):
    # Enumerate the lengths of every star before checking literals.
    for lens in product(range(len(w)+1), repeat=p.count("*")):
        if sum(lens)+len(p)-len(lens)!=len(w):
            continue
        i=0
        spans=iter(lens)
        for token in p:
            if token=="*":
                i+=next(spans)
            elif token in ("?",w[i]):
                i+=1
            else:
                break
        else:
            return True
    return False


def check():
    words=["".join(row) for n in range(6) for row in product("ab",repeat=n)]
    count=0
    for n in range(6):
        for row in product("ab?*",repeat=n):
            p="".join(row)
            for w in words:
                assert matches(p,w)==oracle(p,w)
                count+=1
    return count


if __name__=="__main__":
    print(f"pattern/word pairs: {check()}")
    print(f"a*?b with aabb: {str(matches('a*?b','aabb')).lower()}")
    print(f"a*?b with ab: {str(matches('a*?b','ab')).lower()}")
