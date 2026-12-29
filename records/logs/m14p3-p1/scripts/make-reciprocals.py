"""make-reciprocals.py <doubles found>: reciprocals.txt, each number and the double nearest its reciprocal, by whole numbers."""
import struct, sys
print("# Made outside the repository by factoring 2^k + c and 2^k - c, k from 102 to 107\n# and c from 1 to 28 (specs/0076 ruling C 5): the doubles whose reciprocals lie\n# nearest the middle of two doubles: all nearer it than 13 2^-106, and some farther.\n# the number, the bits of the double nearest its reciprocal")
for l in open(sys.argv[1]):
    x = int(l.split()[0])
    # 1/x is in [2^-53, 2^-52]; the double's 53 bits by whole numbers, never a tie.
    e = 105; q, r = divmod(2**e, x)
    while q >= 2**53: e -= 1; q, r = divmod(2**e, x)
    while q < 2**52: e += 1; q, r = divmod(2**e, x)
    assert 2 * r != x
    q += 2 * r > x
    print(x, struct.pack(">d", q / 2**e).hex())
