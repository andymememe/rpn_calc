use std::str::FromStr;

use bigdecimal::{num_traits::pow, BigDecimal, FromPrimitive, Pow};
use eframe::{egui::{self, RichText, Vec2, ViewportBuilder}};

mod calculator;

struct Calculator {
    stack: calculator::stack::Stack,
    register: calculator::register::Register,
    x: BigDecimal,
    exponent: BigDecimal,
    input: String,
    input_decimal: bool,
    input_mode: bool,
    eex: bool,
    display_decimal: bool,
    display_formatter: calculator::display::DisplayFormatter,
}

impl Default for Calculator {
    fn default() -> Self {
        Calculator {
            stack: calculator::stack::Stack::default(),
            register: calculator::register::Register::default(),
            x: BigDecimal::default(),
            exponent: BigDecimal::default(),
            input: String::default(),
            input_decimal: false,
            input_mode: true,
            eex: true,
            display_decimal: false,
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
                        });
                    });

                ui.add_space(10.0);
                ui.separator();
            });
            
            ui.label(RichText::new(format!("▶ {}", self.display_formatter.format(&self.x))).size(30.0));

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
        // if !self.input_mode {
        //     self.stack.push(self.x.clone());
        //     self.reset_input();
        // }
        // if self.input_decimal && !self.display_decimal {
        //     self.display_decimal = true;
        //     if self.input.len() == 0 {
        //         self.input += "0";
        //     }
        //     self.input += ".";
        // }
        // if !(self.input.len() == 0 && num == 0) {
        //     self.input += format!("{}", num).as_str()
        // }
        // self.update_x();
    }

    fn input_dot(&mut self) {
        // self.input_decimal = true
    }

    fn input_pi(&mut self) {
        // self.input_mode = false;
        // self.x = BigDecimal::from_f64(3.1415926).unwrap();
    }

    fn backspace(&mut self) {
        // if self.input_mode {
        //     self.input.pop();
        //     if self.input.len() > 0 && self.input.chars().last().unwrap_or_default() == '.' {
        //         self.input.pop();
        //         self.display_decimal = false;
        //         self.input_decimal = false
        //     }
        // } else {
        //     self.reset_input();
        // }
        // self.update_x();
    }

    fn enter(&mut self) {
        // TODO: Deal with Exponent
        // self.stack.push(self.x.clone());
        // self.reset_input();
        // self.update_x();
    }

    fn exponentialize(&mut self) {
        if !self.eex {
            // TODO: Remember Exponent
        }
    }

    fn change_sign(&mut self) {
        // if self.input_mode {
        //     if self.input.contains('-') {
        //         self.input = self.input.replace('-', "");
        //     } else {
        //         self.input.insert(0, '-');
        //     }
        //     self.update_x();
        // } else {
        //     self.x = self.x.clone() * -1;
        // }
    }

    fn reset(&mut self) {
        // self.reset_input();
        // self.x = BigDecimal::default();
        // self.stack.reset();
        // self.register.clear();
    }

    fn update_x(&mut self) {
        self.x = BigDecimal::from_str(&self.input).unwrap_or_default();
        if self.x == BigDecimal::default() {
            self.input = "0".to_string();
        }
    }

    fn reset_input(&mut self) {
        self.input = String::default();
        self.input_decimal = false;
        self.input_mode = true;
        self.display_decimal = false;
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
            inner_size: Some(Vec2 { x: 620.0, y: 750.0 }),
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