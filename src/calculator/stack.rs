use bigdecimal::BigDecimal;

#[derive(Default)]
pub struct Stack {
    pub t: BigDecimal,
    pub z: BigDecimal,
    pub y: BigDecimal,
}

impl Stack {
    pub fn push(&mut self, x: BigDecimal) {
        self.t = self.z.clone();
        self.z = self.y.clone();
        self.y = x
    }

    pub fn pop(&mut self) -> BigDecimal {
        let temp: BigDecimal = self.y.clone();
        self.y = self.z.clone();
        self.z = self.t.clone();
        temp
    }

    pub fn roll_down(&mut self, x: BigDecimal) -> BigDecimal {
        let temp: BigDecimal = self.y.clone();
        self.y = self.z.clone();
        self.z = self.t.clone();
        self.t = x;
        temp
    }

    pub fn roll_up(&mut self, x: BigDecimal) -> BigDecimal {
        let temp: BigDecimal = self.t.clone();
        self.t = self.z.clone();
        self.z = self.y.clone();
        self.y = x;
        temp
    }

    pub fn exchange_xy(&mut self, x: BigDecimal) -> BigDecimal {
        let temp: BigDecimal = self.y.clone();
        self.y = x;
        temp
    }

    pub fn reset(&mut self) {
        self.t = BigDecimal::default();
        self.z = BigDecimal::default();
        self.y = BigDecimal::default();
    }
}