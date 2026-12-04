v ← |1 ≤1 ⧻▽⊸≠@?◴            # check if a string only has one type of character, excluding wildcards
p ← |2 ¬˜∊0 ⬚@? ⊕v ˜↯ ⊓⇡⊸[⧻] # for arguments 'n code', checks if code can be printed using n instructions
m ← |1 ⊢▽⤚≡p ⊃(⇡₁⧻)¤         # finds the minimal number of instructions for a code

&fras "input/day-04/input.txt"
/+ ≡(m°□) ⊜□ ¬⊸∊"\r\n"
