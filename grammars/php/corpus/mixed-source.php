<main>
<?php $items = [1, 2]; ?>
<?php foreach ($items as $item) { ?>
<span><?= $item ?></span>
<?php } ?>
<?php if (true) { ?>ready<?php } ?>
<?PHP echo htmlspecialchars('value') ?>
<?php // The close tag ends this comment. ?>
<b>after comment</b>
<?php # Another comment ends here. ?>
<?php /* A block comment keeps ?> literal. */ echo 'done'; ?>
</main>
