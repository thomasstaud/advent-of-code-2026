v ← |1 ≤₁ ⧻▽⊸≠@?◴           # checks if a string only has one type of character, excluding wildcards
p ← |2 ¬˜∊0 ⬚@?⊕v ˜↯ ⊓⇡⊸[⧻] # for arguments 'n code', checks if code can be printed using n instructions
# finds the minimal number of instructions for a code
m ← |1 ⋅⊙◌ ⍢(p+₁ ⋅⊃(∘⊙∘|+₁⊙∘)|=0) 0 0

I  ← |1 /+ ≡(m°□) ⊜□ ¬⊸∊"\r\n"
II ← |1 m ▽ ¬⊸∊"\r\n"

⊃I II &fras "input/day-04/input.txt"
&p $"--- Part One ---\n_\n--- Part Two ---\n_"
