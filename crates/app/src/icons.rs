//! Ícones de traço desenhados no código, numa grade de 24 por 24, e o logo do FinanceFlow.

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Dashboard,
    Transactions,
    Reports,
    Categories,
    Budgets,
    Settings,
    Plus,
    Left,
    Right,
    Check,
    Edit,
    Trash,
    Close,
    Sun,
    Moon,
    Up,
    Down,
    Wallet,
    Safe,
    Download,
    Alert,
    Cart,
    Box,
    Truck,
    History,
    Adjust,
}

pub fn paint(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    let k = size / 24.0;
    let origin = rect.center() - vec2(size, size) / 2.0;
    let at = |x: f32, y: f32| pos2(origin.x + x * k, origin.y + y * k);
    let stroke = Stroke::new((1.8 * k).max(1.2), color);
    let line = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        p.add(Shape::line(points, stroke));
    };
    let block = |x: f32, y: f32, w: f32, h: f32, r: u8| {
        p.rect_stroke(Rect::from_min_max(at(x, y), at(x + w, y + h)), CornerRadius::same((r as f32 * k) as u8), stroke, StrokeKind::Middle);
    };
    let circle = |x: f32, y: f32, r: f32| {
        p.circle_stroke(at(x, y), r * k, stroke);
    };
    match icon {
        Icon::Dashboard => {
            block(3.0, 3.0, 8.0, 10.0, 2);
            block(13.0, 3.0, 8.0, 6.0, 2);
            block(13.0, 11.0, 8.0, 10.0, 2);
            block(3.0, 15.0, 8.0, 6.0, 2);
        }
        Icon::Transactions => {
            line(&[(4.0, 8.0), (19.0, 8.0)]);
            line(&[(15.0, 4.0), (19.0, 8.0), (15.0, 12.0)]);
            line(&[(20.0, 16.0), (5.0, 16.0)]);
            line(&[(9.0, 12.0), (5.0, 16.0), (9.0, 20.0)]);
        }
        Icon::Reports => {
            line(&[(4.0, 3.0), (4.0, 20.0), (21.0, 20.0)]);
            line(&[(9.0, 16.0), (9.0, 12.0)]);
            line(&[(13.5, 16.0), (13.5, 7.0)]);
            line(&[(18.0, 16.0), (18.0, 10.0)]);
        }
        Icon::Categories => {
            line(&[(3.5, 3.5), (12.0, 3.5), (20.5, 12.0), (12.0, 20.5), (3.5, 12.0), (3.5, 3.5)]);
            circle(8.0, 8.0, 1.4);
        }
        Icon::Budgets => {
            circle(12.0, 12.0, 9.0);
            circle(12.0, 12.0, 5.0);
            circle(12.0, 12.0, 1.2);
        }
        Icon::Settings => {
            for (y, knob) in [(6.0, 15.0), (12.0, 8.0), (18.0, 13.0)] {
                line(&[(3.0, y), (knob - 2.5, y)]);
                line(&[(knob + 2.5, y), (21.0, y)]);
                circle(knob, y, 2.5);
            }
        }
        Icon::Plus => {
            line(&[(12.0, 5.0), (12.0, 19.0)]);
            line(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Left => line(&[(14.5, 6.0), (8.5, 12.0), (14.5, 18.0)]),
        Icon::Right => line(&[(9.5, 6.0), (15.5, 12.0), (9.5, 18.0)]),
        Icon::Check => line(&[(5.0, 12.5), (10.0, 17.5), (19.0, 7.0)]),
        Icon::Edit => {
            line(&[(15.0, 4.5), (19.5, 9.0), (8.5, 20.0), (4.0, 20.0), (4.0, 15.5), (15.0, 4.5)]);
            line(&[(12.5, 7.0), (17.0, 11.5)]);
        }
        Icon::Trash => {
            line(&[(4.0, 7.0), (20.0, 7.0)]);
            line(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]);
            line(&[(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)]);
            line(&[(10.0, 11.0), (10.0, 16.0)]);
            line(&[(14.0, 11.0), (14.0, 16.0)]);
        }
        Icon::Close => {
            line(&[(6.0, 6.0), (18.0, 18.0)]);
            line(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Sun => {
            circle(12.0, 12.0, 4.0);
            for i in 0..8 {
                let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                line(&[(12.0 + 7.0 * c, 12.0 + 7.0 * s), (12.0 + 9.5 * c, 12.0 + 9.5 * s)]);
            }
        }
        Icon::Moon => {
            let mut points: Vec<(f32, f32)> = Vec::new();
            let arc = |cx: f32, cy: f32, r: f32, from: f32, to: f32, out: &mut Vec<(f32, f32)>| {
                for i in 0..=20 {
                    let a = (from + (to - from) * i as f32 / 20.0).to_radians();
                    out.push((cx + r * a.cos(), cy + r * a.sin()));
                }
            };
            arc(12.0, 12.0, 8.5, 0.0, 270.0, &mut points);
            arc(17.5, 6.5, 5.6, 184.0, 86.0, &mut points);
            points.push(points[0]);
            line(&points);
        }
        Icon::Up => {
            line(&[(6.0, 18.0), (18.0, 6.0)]);
            line(&[(9.0, 6.0), (18.0, 6.0), (18.0, 15.0)]);
        }
        Icon::Down => {
            line(&[(6.0, 6.0), (18.0, 18.0)]);
            line(&[(18.0, 9.0), (18.0, 18.0), (9.0, 18.0)]);
        }
        Icon::Wallet => {
            block(3.0, 6.0, 18.0, 14.0, 3);
            line(&[(5.0, 6.0), (16.0, 3.0), (17.0, 6.0)]);
            line(&[(15.0, 13.0), (17.0, 13.0)]);
        }
        Icon::Safe => {
            block(3.0, 4.0, 18.0, 15.0, 3);
            circle(12.0, 11.5, 3.5);
            line(&[(12.0, 8.0), (12.0, 11.5)]);
            line(&[(7.0, 19.0), (7.0, 21.0)]);
            line(&[(17.0, 19.0), (17.0, 21.0)]);
        }
        Icon::Download => {
            line(&[(12.0, 4.0), (12.0, 15.0)]);
            line(&[(7.0, 10.5), (12.0, 15.5), (17.0, 10.5)]);
            line(&[(4.0, 20.0), (20.0, 20.0)]);
        }
        Icon::Cart => {
            line(&[(2.5, 4.0), (5.5, 4.0), (8.0, 15.0), (18.5, 15.0), (21.0, 7.5), (6.3, 7.5)]);
            circle(9.5, 19.5, 1.5);
            circle(17.0, 19.5, 1.5);
        }
        Icon::Box => {
            line(&[(12.0, 3.0), (20.5, 7.5), (20.5, 16.5), (12.0, 21.0), (3.5, 16.5), (3.5, 7.5), (12.0, 3.0)]);
            line(&[(3.5, 7.5), (12.0, 12.0), (20.5, 7.5)]);
            line(&[(12.0, 12.0), (12.0, 21.0)]);
        }
        Icon::Truck => {
            line(&[(3.0, 16.5), (3.0, 6.0), (14.0, 6.0), (14.0, 16.5)]);
            line(&[(14.0, 9.5), (18.0, 9.5), (21.0, 13.0), (21.0, 16.5), (19.5, 16.5)]);
            line(&[(9.0, 17.0), (14.5, 17.0)]);
            circle(7.0, 17.5, 1.8);
            circle(17.5, 17.5, 1.8);
        }
        Icon::History => {
            circle(12.0, 12.0, 8.5);
            line(&[(12.0, 7.5), (12.0, 12.0), (15.5, 14.0)]);
        }
        Icon::Adjust => {
            line(&[(8.0, 4.0), (8.0, 20.0)]);
            line(&[(4.5, 7.5), (8.0, 4.0), (11.5, 7.5)]);
            line(&[(16.0, 4.0), (16.0, 20.0)]);
            line(&[(12.5, 16.5), (16.0, 20.0), (19.5, 16.5)]);
        }
        Icon::Alert => {
            line(&[(12.0, 4.0), (21.0, 20.0), (3.0, 20.0), (12.0, 4.0)]);
            line(&[(12.0, 10.0), (12.0, 14.5)]);
            line(&[(12.0, 17.0), (12.0, 17.4)]);
        }
    }
}

/// O logo: moldura, três barras subindo e a seta, em branco sobre quase preto.
pub fn logo(p: &Painter, rect: Rect) {
    let k = rect.width() / 100.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * k;
    let white = Color32::from_rgb(0xF7, 0xF7, 0xF8);
    let stroke = Stroke::new(5.5 * k, white);
    p.rect_filled(rect, CornerRadius::same((22.0 * k) as u8), Color32::from_rgb(0x0B, 0x0C, 0x0E));
    p.rect_stroke(Rect::from_min_max(at(17.0, 17.0), at(83.0, 83.0)), CornerRadius::same((13.0 * k) as u8), stroke, StrokeKind::Middle);
    for (x, y, h) in [(29.0, 61.0, 13.0), (45.5, 53.0, 21.0), (62.0, 43.0, 31.0)] {
        p.rect_filled(Rect::from_min_max(at(x, y), at(x + 9.0, y + h)), CornerRadius::same(1), white);
    }
    p.add(Shape::line(vec![at(29.0, 53.0), at(44.0, 39.0), at(53.0, 44.0), at(70.0, 28.0)], stroke));
    p.add(Shape::line(vec![at(60.0, 28.0), at(70.0, 28.0), at(70.0, 38.0)], stroke));
}
