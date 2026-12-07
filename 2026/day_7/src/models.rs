pub type Element = String;

pub struct Instruction {
    pub element: Element,
    pub condition: Condition,
}

pub enum Condition {
    At { x: i32, y: i32 },
    From { element: Element, dx: i32, dy: i32 },
    Between { first: Element, second: Element },
}
