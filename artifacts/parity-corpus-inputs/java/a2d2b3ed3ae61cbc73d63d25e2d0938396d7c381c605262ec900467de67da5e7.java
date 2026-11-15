
sealed interface A permits B, C {

}

final class B implements A {}
non-sealed interface C extends A {}

