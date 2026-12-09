// SPDX-FileCopyrightText: 2026 Alexander Bartek <dev.alexander3892@proton.me>
// SPDX-License-Identifier: GPL-3.0-or-later

/*
    Island Game: A CLI game where the player wakes up on a beach
    with no memory of what happened or how they got here.

    Copyright (C) 2026 Alexander Bartek <dev.alexander3892@proton.me>

    This program is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

use std::io;

fn main() {
    println!("What is your name?");

    let mut player_name = String::new();

    io::stdin()
        .read_line(&mut player_name)
        .expect("Failed to read line");

    println!("Hello, {player_name}");
}
