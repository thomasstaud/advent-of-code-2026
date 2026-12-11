main = do
  file <- readFile "input/day-11/input.txt"
  let result = foldl interpret 2026 $ lines file
  print result

interpret :: Int -> String -> Int
interpret acc line = if evalCondition acc condition then interpretCmd acc cmd else acc
  where
    (cmd, condition) = span (/= "if") . drop 2 . words $ line

evalCondition :: Int -> [String] -> Bool
evalCondition acc [] = True
evalCondition acc [_, _, ">", value] = acc > read value
evalCondition acc [_, _, "<", value] = acc < read value

interpretCmd acc [_, "+", arg] = acc + read arg
interpretCmd acc [arg, "-", _] = read arg - acc
