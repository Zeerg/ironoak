
func a() {
    a.    // Should error here, and not use 'if' as a field

    if b > c {
        d()
    }
}


func b() {
    b.     // Should error here, and not use 'switch' as a field

    switch v {
    case 1:
        doSomething()
    }
}

