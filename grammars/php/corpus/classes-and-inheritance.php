<?php

class Local extends \Ns\Base implements \Ns\Contract, Other {}
final readonly class FinalRecord extends \Ns\Base implements \Ns\Contract {}
readonly final class OtherRecord {}
abstract readonly class AbstractRecord extends \Ns\Base {}
readonly abstract class OtherAbstractRecord {}
interface Contract extends \Ns\Contract, Other {}
trait UsesTraits { use \Ns\FirstTrait, \Ns\SecondTrait; }
enum State implements \Ns\Contract { case Ready; }
$instance = new class extends \Ns\Base implements \Ns\Contract {};
$withArgs = new class(1) extends \Ns\Base implements \Ns\Contract {};
