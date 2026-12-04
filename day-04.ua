v ← |1 ≤1 ⧻▽⊸≠@?◴            # check if a string only has one type of character, excluding wildcards
p ← |2 ¬˜∊0 ⬚@? ⊕v ˜↯ ⊓⇡⊸[⧻] # for arguments 'n code', checks if code can be printed using n instructions
m ← |1 ⊢▽⤚≡p ⊃(⇡₁⧻)¤         # finds the minimal number of instructions for a code

PartOne ← |1 /+ ≡(m°□) ⊜□ ¬⊸∊"\r\n"
PartTwo ← |1 m ▽ ¬⊸∊"\r\n"

⊃PartOne PartTwo &fras "input/day-04/input.txt"
