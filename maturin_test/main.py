import maturin_test

def main():
    number=maturin_test.Number(5)
    number2=maturin_test.Number(3)
    print(number)
    p1=maturin_test.Point(1,2)
    print(hash(p1))
    p2 = maturin_test.Point(1, 2)
    # eq 行为
    print(p1 == p2)  # True
    c=maturin_test.MyClass()
    print(c.method())
    pass

if __name__ == '__main__':
    main()