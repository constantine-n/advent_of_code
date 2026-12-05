use crate::operation::*;

pub struct CombinationsGenerator {
    current: Vec<usize>,
    available_ops: Vec<Operation>,
    done: bool,
}

impl Iterator for CombinationsGenerator {
    type Item = Vec<Operation>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let combination: Vec<Operation> = self
            .current
            .clone()
            .into_iter()
            .map(|i| self.available_ops[i])
            .collect();

        self.bump_current();

        Some(combination)
    }
}

impl CombinationsGenerator {
    pub fn new(length: usize, available_ops: &Vec<Operation>) -> Self {
        Self {
            current: (0..length).map(|_| 0).collect(),
            available_ops: available_ops.clone(),
            done: false,
        }
    }

    fn max_value(&self) -> Vec<usize> {
        let max_op = self.available_ops.len() - 1;
        self.current.iter().map(|_| max_op).collect()
    }

    fn bump_current(&mut self) {
        self.current[0] += 1;
        let current = self.current.clone();

        for (i, e) in current.iter().enumerate() {
            if *e >= self.available_ops.len() {
                if *e > current.len() - 1 {
                    // overflow, set to max
                    self.current = self.max_value();
                    self.done = true;
                    break;
                } else {
                    self.current[i] = 0;
                    self.current[i + 1] += 1;
                }
            }
        }
    }
}
