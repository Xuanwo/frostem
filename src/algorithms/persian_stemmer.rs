// Generated from persian.sbl by Snowball 3.2.1 - https://snowballstem.org/

#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_mut)]
#![allow(unused_parens)]
#![allow(unused_variables)]
use snowball::SnowballEnv;
use snowball::Among;

#[derive(Clone)]
struct Context {
}

static A_0: &'static [Among<Context>; 13] = &[
    Among("", -1, 7, None),
    Among(" ", 0, 6, None),
    Among("\u{623}", 0, 4, None),
    Among("\u{624}", 0, 5, None),
    Among("\u{625}", 0, 4, None),
    Among("\u{626}", 0, 2, None),
    Among("\u{629}", 0, 3, None),
    Among("\u{643}", 0, 1, None),
    Among("\u{64A}", 0, 2, None),
    Among("\u{654}", 0, 6, None),
    Among("\u{6C0}", 0, 3, None),
    Among("\u{6C1}", 0, 3, None),
    Among("\u{200D}", 0, 6, None),
];

static A_1: &'static [Among<Context>; 17] = &[
    Among("\u{622}", -1, 1, None),
    Among("\u{628}", -1, 1, None),
    Among("\u{628}\u{62F}", 1, -1, None),
    Among("\u{62A}\u{648}", -1, 1, None),
    Among("\u{62E}", -1, 1, None),
    Among("\u{62F}\u{627}", -1, 1, None),
    Among("\u{62F}\u{627}\u{648}", 5, -1, None),
    Among("\u{62F}\u{647}", -1, 1, None),
    Among("\u{631}\u{641}", -1, 1, None),
    Among("\u{631}\u{648}", -1, 1, None),
    Among("\u{634}", -1, 1, None),
    Among("\u{67E}", -1, 1, None),
    Among("\u{6A9}", -1, 1, None),
    Among("\u{6A9}\u{631}\u{628}", 12, -1, None),
    Among("\u{6A9}\u{631}\u{648}", 12, -1, None),
    Among("\u{6AF}", -1, 1, None),
    Among("\u{6CC}", -1, 1, None),
];

static A_2: &'static [Among<Context>; 4] = &[
    Among("\u{645}\u{6CC}", -1, 4, None),
    Among("\u{645}\u{6CC}\u{200C}", 0, 2, None),
    Among("\u{646}\u{645}\u{6CC}", -1, 3, None),
    Among("\u{646}\u{645}\u{6CC}\u{200C}", 2, 1, None),
];

static A_3: &'static [Among<Context>; 4] = &[
    Among("\u{648}\u{627}\u{646}", -1, -1, None),
    Among("\u{633}\u{62A}\u{627}\u{646}", -1, -1, None),
    Among("\u{631}\u{627}\u{646}", -1, -1, None),
    Among("\u{633}\u{627}\u{646}", -1, -1, None),
];

static A_4: &'static [Among<Context>; 33] = &[
    Among("\u{6AF}\u{6CC}\u{644}\u{627}\u{646}", -1, -1, None),
    Among("\u{622}\u{644}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{645}\u{633}\u{644}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{633}\u{644}\u{6CC}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{627}\u{6CC}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{67E}\u{6CC}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{633}\u{627}\u{62E}\u{62A}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{631}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{642}\u{647}\u{631}\u{645}\u{627}\u{646}", 7, -1, None),
    Among("\u{6A9}\u{631}\u{645}\u{627}\u{646}", 7, -1, None),
    Among("\u{62F}\u{631}\u{645}\u{627}\u{646}", 7, -1, None),
    Among("\u{647}\u{645}\u{632}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{633}\u{627}\u{632}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{622}\u{633}\u{645}\u{627}\u{646}", -1, -1, None),
    Among("\u{6CC}\u{648}\u{646}\u{627}\u{646}", -1, -1, None),
    Among("\u{644}\u{628}\u{646}\u{627}\u{646}", -1, -1, None),
    Among("\u{627}\u{635}\u{641}\u{647}\u{627}\u{646}", -1, -1, None),
    Among("\u{67E}\u{627}\u{6CC}\u{627}\u{646}", -1, -1, None),
    Among("\u{628}\u{6CC}\u{627}\u{646}", -1, -1, None),
    Among("\u{62C}\u{631}\u{6CC}\u{627}\u{646}", -1, -1, None),
    Among("\u{627}\u{645}\u{6A9}\u{627}\u{646}", -1, -1, None),
    Among("\u{622}\u{630}\u{631}\u{628}\u{627}\u{6CC}\u{62C}\u{627}\u{646}", -1, -1, None),
    Among("\u{647}\u{645}\u{62F}\u{627}\u{646}", -1, -1, None),
    Among("\u{62E}\u{627}\u{646}\u{62F}\u{627}\u{646}", -1, -1, None),
    Among("\u{632}\u{646}\u{62F}\u{627}\u{646}", -1, -1, None),
    Among("\u{645}\u{6CC}\u{632}\u{627}\u{646}", -1, -1, None),
    Among("\u{622}\u{62A}\u{634}\u{641}\u{634}\u{627}\u{646}", -1, -1, None),
    Among("\u{646}\u{634}\u{627}\u{646}", -1, -1, None),
    Among("\u{627}\u{6CC}\u{634}\u{627}\u{646}", -1, -1, None),
    Among("\u{67E}\u{631}\u{6CC}\u{634}\u{627}\u{646}", -1, -1, None),
    Among("\u{6A9}\u{647}\u{6A9}\u{634}\u{627}\u{646}", -1, -1, None),
    Among("\u{62F}\u{631}\u{62E}\u{634}\u{627}\u{646}", -1, -1, None),
    Among("\u{633}\u{644}\u{637}\u{627}\u{646}", -1, -1, None),
];

static A_5: &'static [Among<Context>; 2] = &[
    Among("\u{627}\u{633}\u{627}\u{62A}\u{6CC}\u{62F}", -1, 2, None),
    Among("\u{627}\u{62E}\u{628}\u{627}\u{631}", -1, 1, None),
];

static A_6: &'static [Among<Context>; 3] = &[
    Among("", -1, 2, None),
    Among("\u{646}", 0, 1, None),
    Among("\u{631}", 0, 1, None),
];

static A_7: &'static [Among<Context>; 22] = &[
    Among("\u{627}\u{645}", -1, 1, None),
    Among("\u{6CC}\u{646}", -1, 1, None),
    Among("\u{62A}\u{631}\u{6CC}\u{646}", 1, 1, None),
    Among("\u{627}\u{646}", -1, 1, None),
    Among("\u{6CC}\u{627}\u{646}", 3, 1, None),
    Among("\u{628}\u{627}\u{646}", 3, 1, None),
    Among("\u{6AF}\u{627}\u{646}", 3, 1, None),
    Among("\u{627}\u{646}\u{647}", -1, 1, None),
    Among("\u{6AF}\u{627}\u{647}", -1, 1, None),
    Among("\u{627}\u{646}\u{6CC}", -1, 2, None),
    Among("\u{6CC}\u{6CC}", -1, 1, None),
    Among("\u{647}\u{627}\u{6CC}", -1, 1, None),
    Among("\u{6AF}\u{6CC}", -1, 3, None),
    Among("\u{647}\u{627}", -1, 1, None),
    Among("\u{646}\u{627}\u{6A9}", -1, 1, None),
    Among("\u{6CC}\u{62A}", -1, 1, None),
    Among("\u{627}\u{62A}", -1, 1, None),
    Among("\u{645}\u{646}\u{62F}", -1, 1, None),
    Among("\u{648}\u{627}\u{631}", -1, 1, None),
    Among("\u{6AF}\u{627}\u{631}", -1, 1, None),
    Among("\u{62A}\u{631}", -1, 4, None),
    Among("\u{627}\u{634}", -1, 1, None),
];

static A_8: &'static [Among<Context>; 14] = &[
    Among("\u{6CC}\u{645}", -1, 1, None),
    Among("\u{627}\u{6CC}\u{645}", 0, 1, None),
    Among("\u{631}\u{641}\u{62A}\u{645}", -1, 2, None),
    Among("\u{627}\u{646}", -1, 3, None),
    Among("\u{62A}\u{647}", -1, 5, None),
    Among("\u{62F}\u{647}", -1, 4, None),
    Among("\u{646}\u{62F}\u{647}", 5, 3, None),
    Among("\u{627}\u{6CC}", -1, 1, None),
    Among("\u{631}\u{641}\u{62A}\u{6CC}", -1, 2, None),
    Among("\u{627}\u{633}\u{62A}", -1, 1, None),
    Among("\u{627}\u{646}\u{62F}", -1, 1, None),
    Among("\u{6CC}\u{62F}", -1, 1, None),
    Among("\u{627}\u{6CC}\u{62F}", 11, 1, None),
    Among("\u{627}\u{633}", -1, 1, None),
];

static A_9: &'static [Among<Context>; 6] = &[
    Among("\u{645}", -1, -1, None),
    Among("\u{6CC}\u{645}", 0, -1, None),
    Among("\u{627}\u{645}", 0, -1, None),
    Among("\u{62F}", -1, -1, None),
    Among("\u{627}\u{646}\u{62F}", 3, -1, None),
    Among("\u{6CC}\u{62F}", 3, -1, None),
];

static G_verb_end: &'static [u8; 4] = &[33, 0, 0, 8];

pub fn stem(env: &mut SnowballEnv) -> bool {
    let mut context = &mut Context {
    };
    let mut among_var;
    let mut i_p1 : i32;
    let mut b_remove_verb_person_endings : bool;
    let mut b_saw_present_prefix : bool;
    b_saw_present_prefix = false;
    let v_1 = env.cursor;
    'lab0: loop {
        'replab1: loop{
            let v_2 = env.cursor;
            'lab2: for _ in 0..1 {
                env.bra = env.cursor;
                among_var = env.find_among(A_0, context);
                env.ket = env.cursor;
                match among_var {
                    1 => {
                        env.slice_from("\u{6A9}");
                    }
                    2 => {
                        env.slice_from("\u{6CC}");
                    }
                    3 => {
                        env.slice_from("\u{647}");
                    }
                    4 => {
                        env.slice_from("\u{627}");
                    }
                    5 => {
                        env.slice_from("\u{648}");
                    }
                    6 => {
                        env.slice_del();
                    }
                    7 => {
                        if env.cursor >= env.limit {
                            break 'lab2;
                        }
                        env.next_char();
                    }
                    _ => ()
                }
                continue 'replab1;
            }
            env.cursor = v_2;
            break 'replab1;
        }
        break 'lab0;
    }
    env.cursor = v_1;
    let v_3 = env.cursor;
    'lab3: loop {
        env.bra = env.cursor;
        if (env.cursor + 3 >= env.limit || (env.current.as_bytes()[(env.cursor + 3) as usize] as u8 != 140 as u8 && env.current.as_bytes()[(env.cursor + 3) as usize] as u8 != 133 as u8)) {
            break 'lab3;
        }

        among_var = env.find_among(A_2, context);
        if among_var == 0 {
            break 'lab3;
        }
        env.ket = env.cursor;
        match among_var {
            1 => {
                if !env.hop(2) {
                    break 'lab3;
                }
                b_saw_present_prefix = true;
            }
            2 => {
                if !env.hop(2) {
                    break 'lab3;
                }
                env.slice_del();
                b_saw_present_prefix = true;
            }
            3 => {
                let v_4 = env.cursor;
                env.limit_backward = env.cursor;
                env.cursor = env.limit;
                if !env.in_grouping_b(G_verb_end, 1578, 1605) {
                    break 'lab3;
                }
                if env.cursor <= env.limit_backward {
                    break 'lab3;
                }
                env.previous_char();
                env.cursor = env.limit_backward;
                env.cursor = v_4;
                'lab4: loop {
                    'golab5: loop {
                        let v_5 = env.cursor;
                        'lab6: loop {
                            if !env.eq_s(&"\u{200C}") {
                                break 'lab6;
                            }
                            env.cursor = v_5;
                            break 'golab5;
                        }
                        env.cursor = v_5;
                        if env.cursor >= env.limit {
                            break 'lab4;
                        }
                        env.next_char();
                    }
                    break 'lab3;
                }
                b_saw_present_prefix = true;
            }
            4 => {
                'lab7: loop {
                    let v_6 = env.cursor;
                    'lab8: loop {
                        let v_7 = env.cursor;
                        env.limit_backward = env.cursor;
                        env.cursor = env.limit;
                        if !env.in_grouping_b(G_verb_end, 1578, 1605) {
                            break 'lab8;
                        }
                        if env.cursor <= env.limit_backward {
                            break 'lab8;
                        }
                        env.previous_char();
                        env.cursor = env.limit_backward;
                        env.cursor = v_7;
                        among_var = env.find_among(A_1, context);
                        if among_var == 0 {
                            break 'lab8;
                        }
                        match among_var {
                            1 => {
                                'lab9: loop {
                                    'golab10: loop {
                                        let v_8 = env.cursor;
                                        'lab11: loop {
                                            if !env.eq_s(&"\u{200C}") {
                                                break 'lab11;
                                            }
                                            env.cursor = v_8;
                                            break 'golab10;
                                        }
                                        env.cursor = v_8;
                                        if env.cursor >= env.limit {
                                            break 'lab9;
                                        }
                                        env.next_char();
                                    }
                                    break 'lab8;
                                }
                                env.slice_del();
                                b_saw_present_prefix = true;
                            }
                            _ => ()
                        }
                        break 'lab7;
                    }
                    env.cursor = v_6;
                    if !env.eq_s(&"\u{62A}\u{648}\u{627}\u{646}") {
                        break 'lab3;
                    }
                    if env.cursor < env.limit {
                        break 'lab3;
                    }
                    env.slice_del();
                    b_saw_present_prefix = true;
                    break 'lab7;
                }
            }
            _ => ()
        }
        break 'lab3;
    }
    env.cursor = v_3;
    let v_9 = env.cursor;
    'lab12: loop {
        'replab13: loop{
            let v_10 = env.cursor;
            'lab14: for _ in 0..1 {
                'golab15: loop {
                    let v_11 = env.cursor;
                    'lab16: loop {
                        env.bra = env.cursor;
                        if !env.eq_s(&"\u{200C}") {
                            break 'lab16;
                        }
                        env.ket = env.cursor;
                        env.slice_del();
                        env.cursor = v_11;
                        break 'golab15;
                    }
                    env.cursor = v_11;
                    if env.cursor >= env.limit {
                        break 'lab14;
                    }
                    env.next_char();
                }
                continue 'replab13;
            }
            env.cursor = v_10;
            break 'replab13;
        }
        break 'lab12;
    }
    env.cursor = v_9;
    i_p1 = env.limit;
    let v_12 = env.cursor;
    'lab17: loop {
        if !env.hop(3) {
            break 'lab17;
        }
        i_p1 = env.cursor;
        break 'lab17;
    }
    env.cursor = v_12;
    env.limit_backward = env.cursor;
    env.cursor = env.limit;
    'replab18: loop{
        let v_13 = env.limit - env.cursor;
        'lab19: for _ in 0..1 {
            let v_14 = env.limit - env.cursor;
            b_remove_verb_person_endings = false;
            'lab20: loop {
                if !b_saw_present_prefix {
                    break 'lab20;
                }
                b_remove_verb_person_endings = true;
                break 'lab20;
            }
            let v_15 = env.limit - env.cursor;
            'lab21: loop {
                if (env.cursor - 7 <= env.limit_backward || env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 134 as u8) {
                    break 'lab21;
                }

                if env.find_among_b(A_4, context) == 0 {
                    break 'lab21;
                }
                if env.cursor > env.limit_backward {
                    break 'lab21;
                }
                break 'lab19;
            }
            env.cursor = env.limit - v_15;
            let v_16 = env.limit - env.cursor;
            'lab22: loop {
                if (env.cursor - 5 <= env.limit_backward || env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 134 as u8) {
                    break 'lab22;
                }

                if env.find_among_b(A_3, context) == 0 {
                    break 'lab22;
                }
                break 'lab19;
            }
            env.cursor = env.limit - v_16;
            'lab23: loop {
                let v_17 = env.limit - env.cursor;
                'lab24: loop {
                    'lab25: loop {
                        let v_18 = env.limit - env.cursor;
                        'lab26: loop {
                            env.ket = env.cursor;
                            if (env.cursor - 9 <= env.limit_backward || (env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 175 as u8 && env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 177 as u8)) {
                                break 'lab26;
                            }

                            among_var = env.find_among_b(A_5, context);
                            if among_var == 0 {
                                break 'lab26;
                            }
                            env.bra = env.cursor;
                            match among_var {
                                1 => {
                                    env.slice_from("\u{62E}\u{628}\u{631}");
                                }
                                2 => {
                                    env.slice_from("\u{627}\u{633}\u{62A}\u{627}\u{62F}");
                                }
                                _ => ()
                            }
                            break 'lab25;
                        }
                        env.cursor = env.limit - v_18;
                        if env.cursor < i_p1 {
                            break 'lab24;
                        }
                        let v_19 = env.limit_backward;
                        env.limit_backward = i_p1;
                        env.ket = env.cursor;
                        among_var = env.find_among_b(A_7, context);
                        if among_var == 0 {
                            env.limit_backward = v_19;
                            break 'lab24;
                        }
                        env.bra = env.cursor;
                        env.limit_backward = v_19;
                        match among_var {
                            1 => {
                                env.slice_del();
                            }
                            2 => {
                                env.slice_from("\u{627}\u{646}");
                            }
                            3 => {
                                if (env.cursor - 1 <= env.limit_backward || (env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 134 as u8 && env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 177 as u8)) {among_var = 2;}
                                else {
                                    among_var = env.find_among_b(A_6, context);
                                }
                                match among_var {
                                    1 => {
                                        env.slice_from("\u{6AF}");
                                    }
                                    2 => {
                                        env.slice_del();
                                    }
                                    _ => ()
                                }
                            }
                            4 => {
                                if env.cursor == i_p1 {
                                    break 'lab24;
                                }
                                env.slice_del();
                            }
                            _ => ()
                        }
                        break 'lab25;
                    }
                    break 'lab23;
                }
                env.cursor = env.limit - v_17;
                'lab27: loop {
                    let v_20 = env.limit - env.cursor;
                    'lab28: loop {
                        env.ket = env.cursor;
                        among_var = env.find_among_b(A_8, context);
                        if among_var == 0 {
                            break 'lab28;
                        }
                        env.bra = env.cursor;
                        match among_var {
                            1 => {
                                if i_p1 > env.cursor {
                                    break 'lab28;
                                }
                                env.slice_del();
                            }
                            2 => {
                                env.slice_from("\u{631}\u{641}\u{62A}");
                            }
                            3 => {
                                if i_p1 > env.cursor {
                                    break 'lab28;
                                }
                                env.slice_del();
                                b_remove_verb_person_endings = true;
                            }
                            4 => {
                                if env.cursor <= env.limit_backward {
                                    break 'lab28;
                                }
                                env.slice_from("\u{62F}");
                                b_remove_verb_person_endings = true;
                            }
                            5 => {
                                if env.cursor <= env.limit_backward {
                                    break 'lab28;
                                }
                                env.slice_from("\u{62A}");
                                b_remove_verb_person_endings = true;
                            }
                            _ => ()
                        }
                        break 'lab27;
                    }
                    env.cursor = env.limit - v_20;
                    if !b_remove_verb_person_endings {
                        break 'lab19;
                    }
                    env.ket = env.cursor;
                    if (env.cursor - 1 <= env.limit_backward || (env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 133 as u8 && env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 175 as u8)) {
                        break 'lab19;
                    }

                    if env.find_among_b(A_9, context) == 0 {
                        break 'lab19;
                    }
                    env.bra = env.cursor;
                    if i_p1 > env.cursor {
                        break 'lab19;
                    }
                    env.slice_del();
                    break 'lab27;
                }
                break 'lab23;
            }
            env.cursor = env.limit - v_14;
            continue 'replab18;
        }
        env.cursor = env.limit - v_13;
        break 'replab18;
    }
    env.cursor = env.limit_backward;
    return true
}
