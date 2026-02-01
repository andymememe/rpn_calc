use std::str::FromStr;

use bigdecimal::{num_traits::pow, BigDecimal, FromPrimitive, Pow};
use eframe::{egui::{self, RichText, Vec2, ViewportBuilder}};

mod calculator;

struct Calculator {
    stack: calculator::stack::Stack,
    register: calculator::register::Register,
    x: BigDecimal,
    input: String,
    display_mode: i8,
    display_formatter: calculator::display::DisplayFormatter,
}

impl Default for Calculator {
    fn default() -> Self {
        Calculator {
            stack: calculator::stack::Stack::default(),
            register: calculator::register::Register::default(),
            x: BigDecimal::default(),
            input: String::default(),
            display_mode: 0,
            display_formatter: calculator::display::DisplayFormatter::new(
                calculator::display::DisplayMode::Fix(16)
            ),
        }
    }
}

impl eframe::App for Calculator {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.set_pixels_per_point(2.0);
        Self::custom_style(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                egui::Frame::group(ui.style())
                    .fill(egui::Color32::from_rgb(204, 204, 204))
                    .corner_radius(egui::CornerRadius::same(10))
                    .show(ui, |ui| {
                        ui.heading("Stack");
                        let available_size = ui.available_size();
                        egui::ScrollArea::vertical().max_height(available_size.y).show(ui, |ui| {
                            ui.label(format!("T: {}", self.display_formatter.format(&self.stack.t)));
                            ui.label(format!("Z: {}", self.display_formatter.format(&self.stack.z)));
                            ui.label(format!("Y: {}", self.display_formatter.format(&self.stack.y)));
                            ui.label(format!("X: {}", self.display_formatter.format(&self.x)));
                        });
                    });

                ui.add_space(10.0);
                ui.separator();
            });
            
            if self.display_mode == 0 {
                ui.label(RichText::new(format!("▶ {}", self.input)).size(30.0));
            } else if self.display_mode == -1 {
                ui.label(RichText::new(format!("{}", self.input)).size(30.0));
            } else {
                ui.label(RichText::new(format!("{}", self.display_formatter.format(&self.x))).size(30.0));
            }

            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.separator();

                egui::Grid::new("main_keypad").spacing([10.0, 10.0]).show(ui, |ui| {
                    let rows = vec![
                        vec!["A", "B", "C", "D", "E", "F"],
                        vec!["STO", "IO", "MODES", "VAR", "LIB", "NXT"],
                        vec!["SIN", "COS", "TAN", "√X", "Y^X", "1/X"],
                        vec!["ALPHA", "7", "8", "9", "÷", "ENTER"],
                        vec!["↖", "4", "5", "6", "×", "CHS"],
                        vec!["↗", "1", "2", "3", "-", "EEX"],
                        vec!["RESET", "0", ".", "π", "+", "◀"],
                    ];

                    for row in rows {
                        for label in row {
                            let button_color = Self::button_color(label);
                            let button = egui::Button::new(label)
                                .min_size(egui::vec2(80.0, 60.0))
                                .fill(button_color)
                                .corner_radius(10.0)
                                .stroke(egui::Stroke::new(1.5, egui::Color32::WHITE));

                            if ui.add(button).clicked() { self.handle_key(label); }
                        }
                        ui.end_row();
                    }
                });
            });
        });
    }
}

impl Calculator {
    fn handle_key(&mut self, key: &str) {
        match key {
            "0" => self.input_number(0),
            "1" => self.input_number(1),
            "2" => self.input_number(2),
            "3" => self.input_number(3),
            "4" => self.input_number(4),
            "5" => self.input_number(5),
            "6" => self.input_number(6),
            "7" => self.input_number(7),
            "8" => self.input_number(8),
            "9" => self.input_number(9),
            "." => self.input_dot(),
            "π" => self.input_pi(),
            "+" => self.add(),
            "-" => self.subtract(),
            "×" => self.multiply(),
            "÷" => self.divide(),
            "◀" => self.backspace(),
            "ENTER" => self.enter(),
            "CHS" => self.change_sign(),
            "EEX" => self.exponentialize(),
            "RESET" => self.reset(),
            _ => ()
        }
        println!("Pressed key: {}", key);
    }

    fn input_number(&mut self, num: u8) {
        if !(self.display_mode == 0) {
            self.reset_input();
        }
        self.input.push_str(&(num.to_string()));
        self.validate_input();
    }

    fn input_dot(&mut self) {
        if !(self.display_mode == 0) {
            self.reset_input();
        }
        self.input.push_str(".");
        self.validate_input();
    }

    fn input_pi(&mut self) {
        self.flush_input();
        self.stack.push(self.x.clone());
        self.x = BigDecimal::from_f64(3.1415926).unwrap();
    }

    fn add(&mut self) {
        self.flush_input();
        self.x = self.stack.pop() + self.x.clone();
    }

    fn subtract(&mut self) {
        self.flush_input();
        self.x = self.stack.pop() - self.x.clone();
    }

    fn multiply(&mut self) {
        self.flush_input();
        self.x = self.stack.pop() * self.x.clone();
    }

    fn divide(&mut self) {
        self.flush_input();
        self.display_mode = 1;
        self.x = self.stack.pop() / self.x.clone();
    }

    fn backspace(&mut self) {
        if self.display_mode == 0 {
            self.input.pop();
        } else {
            self.reset_input();
        }
    }

    fn enter(&mut self) {
        if self.display_mode == 0 {
            self.flush_input();
            self.reset_input();
        } else {
            self.stack.push(self.x.clone());
        }
    }

    fn exponentialize(&mut self) {
        if !self.input.contains('E') {
            self.input.push_str("E");
            self.validate_input();
        }
    }

    fn change_sign(&mut self) {
        if self.display_mode == 0 {
            if self.input.contains('E') {
                if self.input.contains('-') {
                    self.input = self.input.replace("E-", "E");
                } else {
                    self.input = self.input.replace("E", "E-");
                }
            } else {
                if self.input.contains('-') {
                    self.input = self.input.replace('-', "");
                } else {
                    self.input.insert(0, '-');
                }
            }
            self.validate_input();
        } else if self.display_mode == 1 {
            self.x = self.x.clone() * -1;
        }
    }

    fn flush_input(&mut self) {
        self.stack.push(self.x.clone());
        if self.display_mode == 0 {
            if self.input.len() == 0 {
                self.display_mode = 1;
                self.x = BigDecimal::default()
            } else {
                match BigDecimal::from_str(&self.input) {
                    Ok(number) => {
                        self.display_mode = 1;
                        self.x = number
                    },
                    Err(error) => {
                        self.display_mode = -1;
                        self.input = error.to_string()
                    }
                }
            }
        }
    }

    fn reset(&mut self) {
        self.reset_input();
        self.x = BigDecimal::default();
        self.stack.reset();
        self.register.clear();
    }

    fn validate_input(&mut self) {
        if (self.input.contains('-') && self.input.len() > 17) ||
            (!self.input.contains('-') && self.input.len() > 16) {
            self.input.pop().unwrap();
        }
    }

    fn reset_input(&mut self) {
        self.input = String::default();
        self.display_mode = 0;
    }
    
    fn button_color(label: &str) -> egui::Color32 {
        match label {
            "↖" => egui::Color32::from_rgb(255, 153, 51),
            "↗" => egui::Color32::from_rgb(102, 204, 255),
            _ => egui::Color32::GRAY,
        }
    }

    fn custom_style(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals.window_fill = egui::Color32::from_rgb(43, 43, 43);
        ctx.set_style(style);
    }
}

fn main() {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder {
            resizable: Some(false),
            inner_size: Some(Vec2 { x: 620.0, y: 780.0 }),
            ..Default::default()
        },
        ..Default::default()
    };
    eframe::run_native(
        "RPN Calculator",
        options,
        Box::new(|_| Ok(Box::new(Calculator::default()))),
    ).expect("Failed to launch the app");
}