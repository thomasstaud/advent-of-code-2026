# compile
gcc day-03.c -o day-03

# first run: print results for each day
"`n`t[Day 1]`n"
php "day-01.php"
"`n`t[Day 2]`n"
lua "day-02.lua"
"`n`t[Day 3]`n"
.\day-03.exe
"`n`t[Day 4]`n"
uiua "day-04.ua"
"`n`t[Day 5]`n"
raku "day-05.raku"
"`n`t[Day 6]`n"
node "day-06.js"

# second run: just measure total runtime
Measure-Command {
    php "day-01.php"
    lua "day-02.lua"
    .\day-03.exe
    uiua "day-04.ua"
    raku "day-05.raku"
    node "day-06.js"
}
