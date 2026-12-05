grammar ButtonGrammar {
    token TOP { '[' [ <append> | <mult> | <div> | <replace> | <oct> | <bksp> ] ']' }
    token append { <arg> }
    token mult { '*' <arg> }
    token div { '/' <arg> }
    token replace { <arg> '->' <arg> }
    token oct { oct }
    token bksp { bksp }
    token arg { (\d+) }
}

class Button {
    has $.type; # 0: [A], 1: [*A], 2: [/A], 3: [A->B], 4: [oct], 5: [bksp]
    has $.arg1;
    has $.arg2;

    method from-str($str) {
        my $match = ButtonGrammar.parse($str);
        if $match<append> {
            Button.new( type => 0, arg1 => +$match<append><arg>[0]);
        } elsif $match<mult> {
            Button.new( type => 1, arg1 => +$match<mult><arg>[0]);
        } elsif $match<div> {
            Button.new( type => 2, arg1 => +$match<div><arg>[0]);
        } elsif $match<replace> {
            Button.new( type => 3, arg1 => +$match<replace><arg>[0], arg2 => +$match<replace><arg>[1]);
        } elsif $match<oct> {
            Button.new( type => 4);
        } elsif $match<bksp> {
            Button.new( type => 5);
        }
    }

    method press($value) {
        given $.type {
            when 0 { $value * 10 + $.arg1 }
            when 1 { $value * $.arg1 }
            when 2 { $value div $.arg1 }
            when 3 { +($value.Str().subst($.arg1.Str(), $.arg2.Str(), :g)) }
            when 4 { oct($value) }
            when 5 { $value div 10 }
        }
    }
}

sub oct($value) {
    my $i = 0;
    my $res = 0;
    my $rem = $value;
    while $rem > 0 {
        $res += ($rem % 8) * (10 ** $i);
        $rem = $rem div 8;
        $i++;
    }
    $res
}

my $input = slurp "input/day-05/input.txt";
my @buttons;
for $input.trim().split(' ') -> $button-str {
    my $button = Button.from-str($button-str);
    @buttons.push($button);
}

my @part-one-result;
sub part-one($depth, $value) {
    if !($value (elem) @part-one-result) { @part-one-result.push($value) }
    if $depth == 3 { return $value }

    for @buttons -> $button {
        part-one($depth + 1, $button.press($value))
    }
}
part-one(0, 0);

my @part-two-result;
sub part-two($value) {
    if $value (elem) @part-two-result { return }
    @part-two-result.push($value);

    for @buttons -> $button {
        my $new-value = $button.press($value);
        if log($new-value, 10) < 4 {
            part-two($new-value);
        }
    }
}
part-two(0);

say "--- Part One ---\n" ~ @part-one-result.reduce(&infix:<+>);
say "--- Part Two ---\n" ~ @part-two-result.reduce(&infix:<+>);
