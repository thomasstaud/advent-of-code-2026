# first run: print results for each day
"`n`t[Day 1]"
""
php "day-01.php"
"`n`t[Day 2]"
""
lua "day-02.lua"
""

# second run: just measure total runtime
Measure-Command {
    php "day-01.php"
    lua "day-02.lua"
}
