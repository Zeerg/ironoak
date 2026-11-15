
def test_comprehension():
    [x for.    # Should error here, and not use def as a method call

    def valid_func():    # Should parse as valid function
        pass

def test_incomplete_call():
    print(    # Should error here
    class Example:    # Should still parse as valid class definition
        pass

