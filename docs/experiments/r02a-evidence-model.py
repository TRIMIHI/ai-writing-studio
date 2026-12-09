# External development audit only; not application code or runtime dependency.
import base64, hashlib
def verify(chunks, n, h):
    p = 0
    parts = []
    for i, v in chunks:
        if i != p:
            raise ValueError("offset")
        p += len(v)
        parts.append(v)
    raw = base64.b64decode("".join(parts), validate=True)
    if len(raw) != n or hashlib.sha256(raw).hexdigest() != h:
        raise ValueError("integrity")
    return raw

def main():
    b = bytes(range(256))*20
    s = base64.b64encode(b).decode()
    chunks = [(i,s[i:i+3000]) for i in range(0,len(s),3000)]
    h = hashlib.sha256(b).hexdigest()
    assert hashlib.sha256(b"abc").hexdigest() == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    for name,c,n,d,w in [
        ("roundtrip",chunks,len(b),h,True),
        ("truncated",chunks[:-1],len(b),h,False),
        ("duplicate",chunks[:1]+chunks,len(b),h,False),
        ("reordered",chunks[::-1],len(b),h,False),
        ("wrong hash",chunks,len(b),"0"*64,False),
        ("wrong size",chunks,len(b)+1,h,False),
        ("bad base64",[(0,"!!!!")],len(b),h,False),
    ]:
        try:
            verify(c,n,d)
            ok = True
        except ValueError:
            ok = False
        if ok != w:
            raise AssertionError(name)
        print("PASS",name)
if __name__ == "__main__":
    main()
