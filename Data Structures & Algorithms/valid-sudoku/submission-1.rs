impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        // check vertical
        for x in 0..9 {
            let mut number_cell: HashSet<char> = HashSet::new();
            for y in 0..9 {
                if board[y][x] == '.' {
                    continue;
                }

                if number_cell.contains(&board[y][x]) {
                    println!("1false");
                    return false;
                } else {
                    number_cell.insert(board[y][x]);
                }
                
            }
        }

        for y in 0..9 {
            let mut number_cell: HashSet<char> = HashSet::new();
            for x in 0..9 {
                if board[y][x] == '.' {
                    continue;
                }

                if number_cell.contains(&board[y][x]) {
                    println!("2false");
                    return false;
                } else {
                    number_cell.insert(board[y][x]);
                }
            }
        }


        for box_row in 0..3 {
            for box_col in 0..3 {
                let mut number_cell: HashSet<char> = HashSet::new();

                for r in 0..3 {
                    for c in 0..3 {
                        let row_idx = box_row * 3 + r;
                        let col_idx = box_col * 3 + c;
                        let cell_now = board[row_idx][col_idx];

                        if cell_now == '.' {
                            continue;
                        }

                        if !number_cell.insert(cell_now) {
                            return false;
                        }
                    }
                }
            }
        }

        return true;
    }
}
