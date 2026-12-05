struct MinStack {
    stack: Vec<i32>,
    min_stack: Vec<i32>,
}

impl MinStack {
    pub fn new() -> Self {
        return Self { 
            stack: Vec::new(),
            min_stack: Vec::new(),
        };
    }

    pub fn push(&mut self, val: i32) {
        let isize: usize = self.min_stack.len();
        if isize == 0 {
            self.min_stack.push(val);
        }
        for eli in 0..isize {
            if self.min_stack[eli] < val {
                self.min_stack.insert(eli, val);
                break;
            }

            if eli == isize - 1 {
                self.min_stack.push(val);
                break;
            }
        }

        self.stack.push(val);
    }

    pub fn pop(&mut self) {
        let val: i32 = self.stack.pop().unwrap();
        let isize: usize = self.min_stack.len();
        for eli in 0..isize {
            if self.min_stack[eli] == val {
                self.min_stack.remove(eli);
                break;
            }
        }
    }

    pub fn top(&self) -> i32 {
        return *self.stack.last().unwrap();
    }

    pub fn get_min(&mut self) -> i32 {
        return *self.min_stack.last().unwrap();
    }
}
