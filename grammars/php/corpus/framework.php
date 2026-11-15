<?php
namespace Illuminate\Contracts\Support;

interface Arrayable extends Countable, IteratorAggregate {
    public function toArray(): array;
}

namespace Illuminate\Support;

use Illuminate\Contracts\Support\Arrayable as Contract;
use function Illuminate\Support\value;
use const Illuminate\Support\DEFAULT_LIMIT;

#[\Attribute(\Attribute::TARGET_CLASS | \Attribute::IS_REPEATABLE)]
class RouteMarker {
}

abstract class FrameworkCollection extends Illuminate\Support\Collection implements Illuminate\Contracts\Support\Arrayable {
}

readonly class ImmutableFrameworkValue {
}

#[Marker('lazy'), Marker('dog'), Marker(2), Marker(3), Marker]
class AttributeGroupFixture {
}

class ControlSyntaxFixture {
    public const SOURCE = 'laravel';
    public readonly string $name;
    public null $nullValue = null;

    public function as() {
        return $this->name;
    }

    public function array() {
        return $this->name;
    }

    public function for() {
        return $this->name;
    }

    public function float() {
        return $this->name;
    }

    public function null() {
        return $this->nullValue;
    }

    public function clone() {
        return $this->name;
    }

    public function new() {
        return $this->name;
    }

    public function __construct() {
        $this->name = 'framework';
    }

    public function choose(int $kind): string {
        return match ($kind) {
            1, 2 => 'small',
            3 => 'large',
            default => 'unknown',
        };
    }

    public function construct($handler): object {
        return new class($handler) {
            public int $calls = 0;

            public function __construct(private $handler) {
            }

            public function handle() {
                $this->calls = $this->calls + 1;
                return $this->handler;
            }
        };
    }
}

function secretValue(#[\SensitiveParameter] string $value): string {
    return $value;
}

trait ResolvesValues {
    public function resolveValue(?string $key) {
        return $key ?? 'default';
    }
}

trait ConvertsValues {
    public function convertValue($value) {
        return $value;
    }
}

trait UsesAdaptations {
    use ResolvesValues, ConvertsValues {
        convertValue as public convert;
        resolveValue as protected resolve;
        ConvertsValues::convertValue as aliasConvert;
        First::load as private;
        ResolvesValues::resolveValue insteadof ConvertsValues, AnotherTrait;
        ResolvesValues::resolveValue insteadof ConvertsValues, AnotherTrait;
    }
}

trait EmptyAdaptations {
    use ResolvesValues {}
}

class BaseCollection {
    use ResolvesValues, ConvertsValues;
    public string $class = '';
    public ?\UnitEnum $enum = null;

    public function __construct(public array $items = [], protected ?string $label = null, public $guard = 'web') {
    }

    public function toArray(): array {
        return $this->items;
    }

    public function contextual(string $class) {
        return $class;
    }

    public function normalize(int|string $value): int|string {
        return $value;
    }
}

class Collection extends BaseCollection implements Arrayable, JsonSerializable {
    public static $instances = 0;

    #[\Deprecated]
    public function first() {
        return $this->items[0];
    }

    public function keyed() {
        return ['first' => $this->items[0], 'limit' => DEFAULT_LIMIT];
    }

}

$values = [1, 2, 3];
# ordinary [bracket] comment
#
$afterHashComment = true;
$collection = new Collection();
$fullyQualified = new \Illuminate\Support\Collection();
$rootQualified = new \DateTimeImmutable();
$member = 'items';
$collection->{$member} = $values;
$result = $collection->first();
$maybeCollection = $collection?->first();
$maybeDynamic = $collection?->{$member};
$dynamicMethod = $collection->$member();
$keyed = $collection->keyed();
$className = Collection::class;
$fallback = $keyed['missing'] ?? null;
$same = $result === $fallback;
$callback = function ($value) use (&$result) {
    $result = $value;
    return $result;
};
$contextualCapture = function () use ($class) {
    return $class;
};
$reference = function &() {
    return $result;
};
$staticCallback = static function (int $value): int {
    return $value + 1;
};
$mapper = fn($value) => $value * 2;
$typedMapper = static fn(int $value): int => $value * 2;
$mapped = $mapper($result);
$spread = notify(...$values);
$variadic = function (...$values) {
    return $values;
};
$callable = notify(...);
$named = notify(event: new Event, retries: 3);
$spreadArray = [...$values, 4];
$append = [];
$append[] = $result;
$qualifiedClass = \Illuminate\Support\Collection::class;
$bare = new Timebox;
$marshaler = new Marshaler();
$dynamicClass = Collection::class;
$dynamicObject = new $dynamicClass($values);
$dynamicObject->clone();
$cloned = clone $dynamicObject;
$counter = 0;
++ $counter;
$counter--;
$as = 1;
$array = 2;
$for = 3;
$float = 4;
$null = null;
$control = new ControlSyntaxFixture();
$keywordMembers = [$control->as(), $control->array(), $control->for(), $control->float(), $control->null()];
$stringValue = (string) $result;
$integerValue = (int) $result;
$arrayValue = (array) $result;
$isCollection = $result instanceof Collection;
$isEnum = $result instanceof \UnitEnum;
$ready = true;
if (!$resolved = resolveValue()) {
    $resolved = null;
}
$guarded = $ready && $resolved = resolveValue();
$copiedAssignment = clone $resolved = resolveValue();
$castAssignment = (string) $resolved = resolveValue();
$suppressedAssignment = @ $resolved = resolveValue();
$binaryAssignment = 1 + $resolved = resolveValue();
$buffer .= 'next';
$multiplied *= 2;
$divided /= 2;
$remainder %= 2;
$objectValue = (object) ['value' => $resolved];
$object = $objectValue;
$fallbackAssignment = $resolved ?? $resolved = resolveValue();
$shortAssignment = $resolved ?: $resolved = resolveValue();
$precedence = 2 * !$result instanceof Collection;
$suppressed = @file_get_contents('cache.php');
$required = $keyed['required'] ?? throw new RuntimeException('missing');
$fallbackNew = $keyed['missing'] ?: new Timebox;
$thrown = new AuthenticationException;
$notified = notify(new Event);
$multiline = "first line
second line";
$factory = $collection->app->singleton('auth.password', function ($app) {
    return new BaseCollection();
});
function makeTimebox() {
    return new Timebox;
}
function fail() {
    throw new AuthenticationException;
}
foreach ($keyed as $name => $value) {
    echo $name;
}
for (;;) {
    $counter = 1;
}
do {
    $counter--;
} while ($counter > 0);
$cache ??= [];
try {
    $cache['ready'] = true;
} catch (RuntimeException $error) {
    $cache['error'] = $error;
} finally {
    $cache['closed'] = true;
}
