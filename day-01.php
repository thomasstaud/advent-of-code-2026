<?php
$file = "input/day-01/input.txt";
$lines = file($file, FILE_IGNORE_NEW_LINES);

# record ID occurences
$ids = [];
foreach ($lines as $num) {
    if (!array_key_exists($num, $ids)) {
        $ids[$num] = 0;
    }
    $ids[$num] += 1;
}

# find the three most common/rare IDs
#   in a beautiful fashion
$max = [[0, 0], [0, 0], [0, 0]];
$min = [[0, INF], [0, INF], [0, INF]];
foreach ($ids as $id => $count) {
    if ($max[0][1] < $count) {
        $max[2] = $max[1];
        $max[1] = $max[0];
        $max[0] = [$id, $count];
    } elseif ($max[1][1] < $count) {
        $max[2] = $max[1];
        $max[1] = [$id, $count];
    } elseif ($max[2][1] < $count) {
        $max[2] = [$id, $count];
    }

    if ($min[0][1] > $count) {
        $min[2] = $min[1];
        $min[1] = $min[0];
        $min[0] = [$id, $count];
    } elseif ($min[1][1] > $count) {
        $min[2] = $min[1];
        $min[1] = [$id, $count];
    } elseif ($min[2][1] > $count) {
        $min[2] = [$id, $count];
    }
}

# multiply for the result
echo "--- Part One ---\n";
echo $max[0][0] * $max[1][0] * $max[2][0];
echo "\n\n--- Part Two ---\n";
echo $min[0][0] * $min[1][0] * $min[2][0];
echo "\n";
?>