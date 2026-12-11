main = do
  file <- readFile "input/day-11/input.txt"
  let result = foldl interpret 2026 $ lines file
  print result

interpret :: Int -> String -> Int
interpret acc line =
  let splitIf :: String -> String -> (String, String)
      splitIf cmd xs@[_, _, _] = (cmd ++ xs, [])
      splitIf cmd (' ' : 'i' : 'f' : ' ' : condition) = (cmd, condition)
      splitIf cmd (x : xs) = splitIf (cmd ++ [x]) xs
      (cmd, condition) = splitIf [] $ drop 6 line
   in if evalCondition acc condition then interpretCmd acc cmd else acc

evalCondition :: Int -> String -> Bool
evalCondition acc [] = True
evalCondition acc condition = cmp acc value
  where
    cmp = case condition !! 4 of
      '>' -> (>)
      '<' -> (<)
    value = (read . drop 6) condition

interpretCmd acc cmd
  | op == "+" = acc + read b
  | op == "-" = read a - acc
  where
    [a, op, b] = words cmd
