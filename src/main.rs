mod terminal_api;

use terminal_api::*;
use std::thread;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

// Виртуальные коды клавиш Windows
const VK_W: i32 = 0x57;
const VK_S: i32 = 0x53;
const VK_A: i32 = 0x41;
const VK_D: i32 = 0x44;
const VK_UP: i32 = 0x26;
const VK_DOWN: i32 = 0x28;
const VK_LEFT: i32 = 0x25;
const VK_RIGHT: i32 = 0x27;
const VK_ESCAPE: i32 = 0x1B;
const VK_R: i32 = 0x52;
const VK_Q: i32 = 0x51;

static FIELD_SIZE: i32 = 16;
static TILE_CHAR: &str = "██";

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    UP, DOWN, RIGHT, LEFT,
}

#[derive(Clone, Copy, PartialEq)]
struct IntVec2 {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum CellType {
    EMPTY,
    APPLE,
    SNAKE,
}

#[derive(Clone, Copy)]
struct Cell {
    kind: CellType,
}

fn get_delta(dir: Direction) -> IntVec2 {
    match dir {
        Direction::UP    => IntVec2 { x: 0,  y: -1 },
        Direction::DOWN  => IntVec2 { x: 0,  y: 1  },
        Direction::RIGHT => IntVec2 { x: 1,  y: 0  },
        Direction::LEFT  => IntVec2 { x: -1, y: 0  },
    }
}

fn add_clamp(vec1: IntVec2, vec2: IntVec2) -> IntVec2 {
    IntVec2 {
        x: (vec1.x + vec2.x).rem_euclid(FIELD_SIZE),
        y: (vec1.y + vec2.y).rem_euclid(FIELD_SIZE),
    }
}

fn generate_snake(
    target_length: i32,
    cells: &mut [[Cell; FIELD_SIZE as usize]; FIELD_SIZE as usize],
    snake: &mut Vec<IntVec2>,
    dir: Direction,
) {
    let delta_invert = get_delta(dir);
    let delta = IntVec2 { x: -delta_invert.x, y: -delta_invert.y };
    let start = snake[0];
    for i in 1..target_length {
        let target_delta = IntVec2 { x: i * delta.x, y: i * delta.y };
        let pos = add_clamp(start, target_delta);
        snake.push(pos);
        cells[pos.y as usize][pos.x as usize].kind = CellType::SNAKE;
    }
}

fn generate_apple(cells: &mut [[Cell; FIELD_SIZE as usize]; FIELD_SIZE as usize]) {
    let mut attempts = 0;
    let mut generated = false;
    while !generated && attempts < 1000 {
        let x = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos() as i32
            % FIELD_SIZE)
            .abs();
        let y = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos() as i32
            / 1000
            % FIELD_SIZE)
            .abs();
        if cells[y as usize][x as usize].kind == CellType::EMPTY {
            cells[y as usize][x as usize].kind = CellType::APPLE;
            generated = true;
        }
        attempts += 1;
        thread::sleep(Duration::from_nanos(1));
    }
}

fn move_snake(
    cells: &mut [[Cell; FIELD_SIZE as usize]; FIELD_SIZE as usize],
    snake: &mut Vec<IntVec2>,
    direction: Direction,
    game: &mut bool,
) {
    let head = snake[0];
    let delta = get_delta(direction);
    let new_head = add_clamp(head, delta);

    // Проверка столкновения с собой
    if cells[new_head.y as usize][new_head.x as usize].kind == CellType::SNAKE {
        *game = false;
        return;
    }

    let mut enlarge = false;
    // Проверка еды
    if cells[new_head.y as usize][new_head.x as usize].kind == CellType::APPLE {
        enlarge = true;
    }

    // Движение хвоста
    if !enlarge {
        let tail = snake.pop().unwrap();
        cells[tail.y as usize][tail.x as usize].kind = CellType::EMPTY;
    }

    snake.insert(0, new_head);
    cells[new_head.y as usize][new_head.x as usize].kind = CellType::SNAKE;

    // Генерация нового яблока ПОСЛЕ движения
    if enlarge {
        generate_apple(cells);
    }
}

fn main() {
    // Обработчик Ctrl+C для восстановления курсора
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    }).unwrap_or(());

    // Инициализация терминала
    init_terminal("Snake Game");
    set_terminal_size(FIELD_SIZE * 2 + 10, FIELD_SIZE + 5);

    let cap = KB * 4; // Используем KB напрямую, так как KB4 рекурсивен
    let mut buffer = String::with_capacity(cap as usize);
    let mut buffer_len = 0i32;

    // Инициализация игры
    let mut cells: [[Cell; FIELD_SIZE as usize]; FIELD_SIZE as usize] =
        [[Cell { kind: CellType::EMPTY }; FIELD_SIZE as usize]; FIELD_SIZE as usize];

    let mut snake: Vec<IntVec2> = Vec::new();
    snake.push(IntVec2 {
        x: FIELD_SIZE / 2,
        y: FIELD_SIZE / 2,
    });
    cells[snake[0].y as usize][snake[0].x as usize].kind = CellType::SNAKE;

    let start_dir = Direction::RIGHT;
    generate_snake(FIELD_SIZE / 8 + 1, &mut cells, &mut snake, start_dir);
    generate_apple(&mut cells);

    let mut game = true;
    let mut pause = false;
    let mut current_dir = start_dir;
    let move_interval = Duration::from_millis(150);
    let mut last_move = Instant::now();

    println!("Управление: WASD/Стрелки, R - рестарт, Esc - пауза/выход, Q - ускорить");
    println!("Нажмите Enter чтобы начать...");
    let mut input_line = String::new();
    std::io::stdin().read_line(&mut input_line).unwrap();

    // Безопасный выход с восстановлением курсора
    let cleanup = |running: &AtomicBool| {
        running.store(false, Ordering::SeqCst);
        restore_cursor();
        println!("\nИгра завершена.");
    };

    loop {
        if !running.load(Ordering::SeqCst) {
            restore_cursor();
            println!("\nИгра завершена (Ctrl+C).");
            break;
        }

        // Опрос клавиатуры
        let is_pressed = |vk: i32| unsafe {
            (windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(vk) as u16 & 0x8000) != 0
        };

        if is_pressed(VK_W) || is_pressed(VK_UP) {
            if current_dir != Direction::DOWN {
                current_dir = Direction::UP;
            }
        }
        if is_pressed(VK_S) || is_pressed(VK_DOWN) {
            if current_dir != Direction::UP {
                current_dir = Direction::DOWN;
            }
        }
        if is_pressed(VK_D) || is_pressed(VK_RIGHT) {
            if current_dir != Direction::LEFT {
                current_dir = Direction::RIGHT;
            }
        }
        if is_pressed(VK_A) || is_pressed(VK_LEFT) {
            if current_dir != Direction::RIGHT {
                current_dir = Direction::LEFT;
            }
        }

        // Пауза/Выход по Esc
        if is_pressed(VK_ESCAPE) {
            if pause {
                pause = false;
            } else {
                // Выход из игры
                restore_cursor();
                println!("\nИгра завершена (Esc).");
                return;
            }
            thread::sleep(Duration::from_millis(200));
        }

        // Рестарт
        if is_pressed(VK_R) {
            for y in 0..FIELD_SIZE as usize {
                for x in 0..FIELD_SIZE as usize {
                    cells[y][x] = Cell { kind: CellType::EMPTY };
                }
            }
            snake.clear();
            snake.push(IntVec2 {
                x: FIELD_SIZE / 2,
                y: FIELD_SIZE / 2,
            });
            cells[snake[0].y as usize][snake[0].x as usize].kind = CellType::SNAKE;
            generate_snake(FIELD_SIZE / 8 + 1, &mut cells, &mut snake, current_dir);
            generate_apple(&mut cells);
            game = true;
            pause = false;
            last_move = Instant::now();
            thread::sleep(Duration::from_millis(200));
        }

        let current_interval = if is_pressed(VK_Q) {
            Duration::from_millis(50)
        } else {
            move_interval
        };

        if pause || !game {
            thread::sleep(Duration::from_millis(50));
        }

        // UPDATE
        if !pause && game && last_move.elapsed() >= current_interval {
            move_snake(&mut cells, &mut snake, current_dir, &mut game);
            last_move = Instant::now();
        }

        // DRAW
        buffer.clear();
        buffer_len = 0;

        // Очистка экрана
        clear_area_buffer(&mut buffer, &mut buffer_len, cap);

        // Начало кадра (курсор в начало)
        begin_draw_buffer(&mut buffer, &mut buffer_len, cap);

        // Рисуем поле
        for y in 0..FIELD_SIZE as usize {
            for x in 0..FIELD_SIZE as usize {
                match cells[y][x].kind {
                    CellType::APPLE => {
                        draw_colored_buffer(
                            TILE_CHAR,
                            &mut buffer,
                            &mut buffer_len,
                            cap,
                            Color::RED,
                            Color::BLACK,
                        );
                    }
                    CellType::SNAKE => {
                        let is_head = snake[0].x == x as i32 && snake[0].y == y as i32;
                        let color = if is_head { Color::LIME } else { Color::GREEN };
                        draw_colored_buffer(
                            TILE_CHAR,
                            &mut buffer,
                            &mut buffer_len,
                            cap,
                            color,
                            Color::BLACK,
                        );
                    }
                    CellType::EMPTY => {
                        draw_colored_buffer(
                            "  ",
                            &mut buffer,
                            &mut buffer_len,
                            cap,
                            Color::new(30, 30, 30, 255),
                            Color::BLACK,
                        );
                    }
                }
            }
            buffer_insert("\n", &mut buffer, &mut buffer_len, cap);
        }

        // UI
        let score = format!("Length: {} ", snake.len());
        draw_colored_buffer(
            &score,
            &mut buffer,
            &mut buffer_len,
            cap,
            Color::WHITE,
            Color::BLACK,
        );

        if !game {
            draw_colored_buffer(
                "GAME OVER! Press R to restart.",
                &mut buffer,
                &mut buffer_len,
                cap,
                Color::RED,
                Color::BLACK,
            );
        } else if pause {
            draw_colored_buffer(
                "PAUSED. Press Esc to exit.",
                &mut buffer,
                &mut buffer_len,
                cap,
                Color::YELLOW,
                Color::BLACK,
            );
        }

        // Вывод буфера
        end_draw_buffer(&mut buffer);

        thread::sleep(Duration::from_millis(16));
    }

    // Финальное восстановление курсора
    restore_cursor();
}