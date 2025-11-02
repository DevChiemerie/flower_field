pub struct Garden {
    board: Vec<Vec<char>>,
}

impl Garden {
    pub fn new(board: &[&str]) -> Self {
        let board = board.iter().map(|&row| row.chars().collect()).collect();
        Garden { board }
    }

    pub fn count_flowers(&self) -> usize {
        self.board.iter().flatten().filter(|&&c| c == '*').count()
    }

    pub fn count_adjacent_flowers(&self, row: usize, col: usize) -> usize {
        let directions = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];

        directions
            .iter()
            .filter_map(|&(dr, dc)| {
                let new_row = row as isize + dr;
                let new_col = col as isize + dc;

                if new_row >= 0
                    && new_row < self.board.len() as isize
                    && new_col >= 0
                    && new_col < self.board[0].len() as isize
                {
                    Some(self.board[new_row as usize][new_col as usize])
                } else {
                    None
                }
            })
            .filter(|&c| c == '*')
            .count()
    }

    pub fn annotate(&self) -> Vec<String> {
        let mut annotated_board = vec![vec![' '; self.board[0].len()]; self.board.len()];

        for row in 0..self.board.len() {
            for col in 0..self.board[0].len() {
                if self.board[row][col] == '*' {
                    annotated_board[row][col] = '*';
                } else {
                    let count = self.count_adjacent_flowers(row, col);
                    if count > 0 {
                        annotated_board[row][col] =
                            std::char::from_digit(count as u32, 10).unwrap();
                    }
                }
            }
        }

        annotated_board
            .into_iter()
            .map(|row| row.into_iter().collect())
            .collect()
    }
}

fn main() {
    let garden = Garden::new(&["*  *", " *  ", "  * ", "* **"]);
    for row in garden.annotate() {
        println!("{}", row);
    }
}
