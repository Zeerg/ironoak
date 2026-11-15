<?php
// Long identifier, literal, and comment exercise byte-scanning paths.
$identifier_with_many_ascii_letters_0123456789_and_more_ascii_letters_abcdefghijklmnopqrstuvwxyz = 42;
$long_text = "This is a deliberately long single-line string used to test maximal munch and scanning across many ordinary bytes without interpolation or line breaks.";
/* This comment is deliberately long and remains on one line so the lexer must scan its full body before it can recognize the next token. */

$value01 = 1 + 2 * 3;
$value02 = 2 + 3 * 4;
$value03 = 3 + 4 * 5;
$value04 = 4 + 5 * 6;
$value05 = 5 + 6 * 7;
$value06 = 6 + 7 * 8;
$value07 = 7 + 8 * 9;
$value08 = 8 + 9 * 10;
$value09 = 9 + 10 * 11;
$value10 = 10 + 11 * 12;
$value11 = 11 + 12 * 13;
$value12 = 12 + 13 * 14;
$value13 = 13 + 14 * 15;
$value14 = 14 + 15 * 16;
$value15 = 15 + 16 * 17;
$value16 = 16 + 17 * 18;
$value17 = 17 + 18 * 19;
$value18 = 18 + 19 * 20;
$value19 = 19 + 20 * 21;
$value20 = 20 + 21 * 22;
$value21 = 21 + 22 * 23;
$value22 = 22 + 23 * 24;
$value23 = 23 + 24 * 25;
$value24 = 24 + 25 * 26;
$value25 = 25 + 26 * 27;
$value26 = 26 + 27 * 28;
$value27 = 27 + 28 * 29;
$value28 = 28 + 29 * 30;
$value29 = 29 + 30 * 31;
$value30 = 30 + 31 * 32;
$value31 = 31 + 32 * 33;
$value32 = 32 + 33 * 34;
$value33 = 33 + 34 * 35;
$value34 = 34 + 35 * 36;
$value35 = 35 + 36 * 37;
$value36 = 36 + 37 * 38;
$value37 = 37 + 38 * 39;
$value38 = 38 + 39 * 40;
$value39 = 39 + 40 * 41;
$value40 = 40 + 41 * 42;

function stress_sum(int $left, int $right = 0) {
    $total = $left + $right;
    if ($total >= 10) {
        return $total;
    } else {
        return $total + 1;
    }
}
?>
