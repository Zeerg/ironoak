
<?php

<<<'PHP'
<?php echo phpversion().PHP_SAPI;
PHP;

<<<'EOF'

EOF;

<<< 'EOF'

EOF;

<<< 'EOF'
EOF;

<<< 'EOF'



EOF;

// this should not be parsed as valid but it is
<<<'EOF' EOF;

<<< 'EOF'
\x0b, \x0c or \x0d
EOF;

<<< 'EOF'
\x0b
EOF;

<<< 'EOF'
\x0c
EOF;

<<< 'EOF'
\x0d
EOF;

<<< 'EOF'
This is a test

with multiple

     lines
EOF;

<<< 'EOF'
b'asdfasdf'
EOF;

<<< 'EOF'
$this->atlas?->go();
EOF;

