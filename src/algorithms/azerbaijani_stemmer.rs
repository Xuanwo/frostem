// Generated from azerbaijani.sbl by Snowball 3.2.1 - https://snowballstem.org/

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

static A_0: &'static [Among<Context>; 2] = &[
    Among("qarabağ", -1, -1, None),
    Among("türkiyə", -1, -1, None),
];

static A_1: &'static [Among<Context>; 2] = &[
    Among("a", -1, 1, None),
    Among("ə", -1, 2, None),
];

static A_2: &'static [Among<Context>; 4] = &[
    Among("i", -1, 2, None),
    Among("u", -1, 3, None),
    Among("ı", -1, 1, None),
    Among("ü", -1, 4, None),
];

static A_3: &'static [Among<Context>; 2] = &[
    Among("ki", -1, 2, None),
    Among("kı", -1, 1, None),
];

static A_4: &'static [Among<Context>; 2] = &[
    Among("y", -1, 2, None),
    Among("ğ", -1, 1, None),
];

static G_vowel: &'static [u8; 64] = &[17, 65, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 8, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

static G_back_vowel: &'static [u8; 27] = &[1, 64, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

static G_front_vowel: &'static [u8; 63] = &[17, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 130, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16];

static G_ai_vowel: &'static [u8; 27] = &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

static G_ei_vowel: &'static [u8; 63] = &[17, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16];

static G_ou_vowel: &'static [u8; 1] = &[65];

static G_round_front_vowel: &'static [u8; 1] = &[65];

static G_n_buffer_vowel: &'static [u8; 63] = &[17, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 130, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16];

static G_soft_vowel: &'static [u8; 63] = &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

fn r_n_buffer(env: &mut SnowballEnv, context: &mut Context) -> bool {
    'lab0: loop {
        'lab1: loop {
            if !env.in_grouping_b(G_n_buffer_vowel, 101, 601) {
                break 'lab1;
            }
            break 'lab0;
        }
        if !env.eq_s_b(&"ya") {
            return false;
        }
        break 'lab0;
    }
    return true
}

fn r_A(env: &mut SnowballEnv, context: &mut Context) -> bool {
    let mut among_var;
    if (env.cursor <= env.limit_backward || (env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 97 as u8 && env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 153 as u8)) {
        return false;
    }

    among_var = env.find_among_b(A_1, context);
    if among_var == 0 {
        return false;
    }
    match among_var {
        1 => {
            let v_1 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                return false;
            }
            if !env.in_grouping_b(G_back_vowel, 97, 305) {
                return false;
            }
            env.cursor = env.limit - v_1;
        }
        2 => {
            let v_2 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                return false;
            }
            if !env.in_grouping_b(G_front_vowel, 101, 601) {
                return false;
            }
            env.cursor = env.limit - v_2;
        }
        _ => ()
    }
    return true
}

fn r_I(env: &mut SnowballEnv, context: &mut Context) -> bool {
    let mut among_var;
    among_var = env.find_among_b(A_2, context);
    if among_var == 0 {
        return false;
    }
    match among_var {
        1 => {
            let v_1 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                return false;
            }
            if !env.in_grouping_b(G_ai_vowel, 97, 305) {
                return false;
            }
            env.cursor = env.limit - v_1;
        }
        2 => {
            let v_2 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                return false;
            }
            if !env.in_grouping_b(G_ei_vowel, 101, 601) {
                return false;
            }
            env.cursor = env.limit - v_2;
        }
        3 => {
            let v_3 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                return false;
            }
            if !env.in_grouping_b(G_ou_vowel, 111, 117) {
                return false;
            }
            env.cursor = env.limit - v_3;
        }
        4 => {
            let v_4 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                return false;
            }
            if !env.in_grouping_b(G_round_front_vowel, 246, 252) {
                return false;
            }
            env.cursor = env.limit - v_4;
        }
        _ => ()
    }
    return true
}

pub fn stem(env: &mut SnowballEnv) -> bool {
    let mut context = &mut Context {
    };
    let mut among_var;
    let mut b_vowel_ending : bool;
    let mut i_protect : i32;
    let mut i_p4 : i32;
    let mut i_p3 : i32;
    let mut i_p2 : i32;
    'lab0: loop {
        let v_1 = env.cursor;
        'lab1: loop {
            env.bra = env.cursor;
            if !env.eq_s(&"ı") {
                break 'lab1;
            }
            env.ket = env.cursor;
            env.slice_from("i");
            break 'lab1;
        }
        env.cursor = v_1;
        let v_2 = env.cursor;
        'lab2: loop {
            'replab3: loop{
                let v_3 = env.cursor;
                'lab4: for _ in 0..1 {
                    'golab5: loop {
                        'lab6: loop {
                            if !env.eq_s(&"i") {
                                break 'lab6;
                            }
                            break 'golab5;
                        }
                        if env.cursor >= env.limit {
                            break 'lab4;
                        }
                        env.next_char();
                    }
                    let v_4 = env.cursor;
                    'lab7: loop {
                        env.bra = env.cursor;
                        let mut v_5 = 1;
                        'replab8: loop{
                            'lab9: for _ in 0..1 {
                                if !env.eq_s(&"̇") {
                                    break 'lab9;
                                }
                                v_5 -= 1;
                                continue 'replab8;
                            }
                            break 'replab8;
                        }
                        if v_5 > 0 {
                            env.cursor = v_4;
                            break 'lab7;
                        }
                        env.ket = env.cursor;
                        env.slice_del();
                        break 'lab7;
                    }
                    continue 'replab3;
                }
                env.cursor = v_3;
                break 'replab3;
            }
            break 'lab2;
        }
        env.cursor = v_2;
        break 'lab0;
    }
    b_vowel_ending = false;
    let v_6 = env.cursor;
    for _ in 0..2 {
        if !env.go_out_grouping(G_vowel, 97, 601) {
            return false;
        }
        env.next_char();
    }
    env.cursor = v_6;
    'lab10: loop {
        i_p2 = env.limit;
        i_p3 = env.limit;
        i_p4 = env.limit;
        let v_8 = env.cursor;
        'lab11: loop {
            if !env.hop(2) {
                break 'lab11;
            }
            i_p2 = env.cursor;
            if env.cursor >= env.limit {
                break 'lab11;
            }
            env.next_char();
            i_p3 = env.cursor;
            if env.cursor >= env.limit {
                break 'lab11;
            }
            env.next_char();
            i_p4 = env.cursor;
            break 'lab11;
        }
        env.cursor = v_8;
        i_protect = 0;
        let v_9 = env.cursor;
        'lab12: loop {
            if (env.cursor + 7 >= env.limit || (env.current.as_bytes()[(env.cursor + 7) as usize] as u8 != 159 as u8 && env.current.as_bytes()[(env.cursor + 7) as usize] as u8 != 201 as u8)) {
                break 'lab12;
            }

            if env.find_among(A_0, context) == 0 {
                break 'lab12;
            }
            i_protect = env.cursor;
            if i_p2 >= i_protect {
                break 'lab12;
            }
            i_p2 = i_protect;
            if i_p3 >= i_protect {
                break 'lab12;
            }
            i_p3 = i_protect;
            if i_p4 >= i_protect {
                break 'lab12;
            }
            i_p4 = i_protect;
            break 'lab12;
        }
        env.cursor = v_9;
        break 'lab10;
    }
    env.limit_backward = env.cursor;
    env.cursor = env.limit;
    'lab13: loop {
        let v_10 = env.limit - env.cursor;
        'lab14: loop {
            env.ket = env.cursor;
            if !env.eq_s_b(&"r") {
                break 'lab14;
            }
            if !r_I(env, context) {
                break 'lab14;
            }
            if !env.eq_s_b(&"d") {
                break 'lab14;
            }
            if i_p2 > env.cursor {
                break 'lab14;
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab14;
        }
        env.cursor = env.limit - v_10;
        let v_11 = env.limit - env.cursor;
        'lab15: loop {
            env.ket = env.cursor;
            if (env.cursor - 1 <= env.limit_backward || (env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 105 as u8 && env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 177 as u8)) {
                break 'lab15;
            }

            among_var = env.find_among_b(A_3, context);
            if among_var == 0 {
                break 'lab15;
            }
            match among_var {
                1 => {
                    let v_12 = env.limit - env.cursor;
                    if !env.eq_s_b(&"da") {
                        break 'lab15;
                    }
                    env.cursor = env.limit - v_12;
                }
                2 => {
                    let v_13 = env.limit - env.cursor;
                    if !env.eq_s_b(&"də") {
                        break 'lab15;
                    }
                    env.cursor = env.limit - v_13;
                }
                _ => ()
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab15;
        }
        env.cursor = env.limit - v_11;
        let v_14 = env.limit - env.cursor;
        'lab16: loop {
            'lab17: loop {
                let v_15 = env.limit - env.cursor;
                'lab18: loop {
                    env.ket = env.cursor;
                    'lab19: loop {
                        let v_16 = env.limit - env.cursor;
                        'lab20: loop {
                            if !env.eq_s_b(&"n") {
                                break 'lab20;
                            }
                            'lab21: loop {
                                let v_17 = env.limit - env.cursor;
                                'lab22: loop {
                                    if !r_A(env, context) {
                                        break 'lab22;
                                    }
                                    if !env.eq_s_b(&"nd") {
                                        break 'lab22;
                                    }
                                    break 'lab21;
                                }
                                env.cursor = env.limit - v_17;
                                if !r_I(env, context) {
                                    break 'lab20;
                                }
                                if !env.eq_s_b(&"n") {
                                    break 'lab20;
                                }
                                break 'lab21;
                            }
                            break 'lab19;
                        }
                        env.cursor = env.limit - v_16;
                        'lab23: loop {
                            if !r_A(env, context) {
                                break 'lab23;
                            }
                            'lab24: loop {
                                'lab25: loop {
                                    if !env.eq_s_b(&"nd") {
                                        break 'lab25;
                                    }
                                    break 'lab24;
                                }
                                if !env.eq_s_b(&"n") {
                                    break 'lab23;
                                }
                                break 'lab24;
                            }
                            break 'lab19;
                        }
                        env.cursor = env.limit - v_16;
                        if !r_I(env, context) {
                            break 'lab18;
                        }
                        if !env.eq_s_b(&"n") {
                            break 'lab18;
                        }
                        break 'lab19;
                    }
                    env.bra = env.cursor;
                    let v_18 = env.limit - env.cursor;
                    if !r_I(env, context) {
                        break 'lab18;
                    }
                    'lab26: loop {
                        let v_19 = env.limit - env.cursor;
                        'lab27: loop {
                            if !env.eq_s_b(&"r") {
                                break 'lab27;
                            }
                            if !r_A(env, context) {
                                break 'lab27;
                            }
                            if !env.eq_s_b(&"l") {
                                break 'lab27;
                            }
                            break 'lab26;
                        }
                        env.cursor = env.limit - v_19;
                        if !env.out_grouping_b(G_vowel, 97, 601) {
                            break 'lab18;
                        }
                        break 'lab26;
                    }
                    env.cursor = env.limit - v_18;
                    env.slice_del();
                    b_vowel_ending = false;
                    break 'lab17;
                }
                env.cursor = env.limit - v_15;
                'lab28: loop {
                    env.ket = env.cursor;
                    'lab29: loop {
                        let v_20 = env.limit - env.cursor;
                        'lab30: loop {
                            if !env.eq_s_b(&"n") {
                                break 'lab30;
                            }
                            if !r_A(env, context) {
                                break 'lab30;
                            }
                            if !env.eq_s_b(&"d") {
                                break 'lab30;
                            }
                            if i_p2 > env.cursor {
                                break 'lab30;
                            }
                            break 'lab29;
                        }
                        env.cursor = env.limit - v_20;
                        'lab31: loop {
                            if !r_A(env, context) {
                                break 'lab31;
                            }
                            if !env.eq_s_b(&"d") {
                                break 'lab31;
                            }
                            if i_p2 > env.cursor {
                                break 'lab31;
                            }
                            break 'lab29;
                        }
                        env.cursor = env.limit - v_20;
                        'lab32: loop {
                            if !r_A(env, context) {
                                break 'lab32;
                            }
                            if !env.eq_s_b(&"l") {
                                break 'lab32;
                            }
                            'lab33: loop {
                                let v_21 = env.limit - env.cursor;
                                'lab34: loop {
                                    if !env.eq_s_b(&"y") {
                                        break 'lab34;
                                    }
                                    let v_22 = env.limit - env.cursor;
                                    if !env.in_grouping_b(G_vowel, 97, 601) {
                                        break 'lab34;
                                    }
                                    env.cursor = env.limit - v_22;
                                    if i_p4 > env.cursor {
                                        break 'lab34;
                                    }
                                    break 'lab33;
                                }
                                env.cursor = env.limit - v_21;
                                let v_23 = env.limit - env.cursor;
                                if !env.out_grouping_b(G_vowel, 97, 601) {
                                    break 'lab32;
                                }
                                env.cursor = env.limit - v_23;
                                if i_p4 > env.cursor {
                                    break 'lab32;
                                }
                                break 'lab33;
                            }
                            break 'lab29;
                        }
                        env.cursor = env.limit - v_20;
                        'lab35: loop {
                            if !env.eq_s_b(&"n") {
                                break 'lab35;
                            }
                            if !r_I(env, context) {
                                break 'lab35;
                            }
                            if !env.eq_s_b(&"n") {
                                break 'lab35;
                            }
                            let v_24 = env.limit - env.cursor;
                            if !r_n_buffer(env, context) {
                                break 'lab35;
                            }
                            env.cursor = env.limit - v_24;
                            if i_p4 > env.cursor {
                                break 'lab35;
                            }
                            break 'lab29;
                        }
                        env.cursor = env.limit - v_20;
                        'lab36: loop {
                            if !r_A(env, context) {
                                break 'lab36;
                            }
                            if !env.eq_s_b(&"y") {
                                break 'lab36;
                            }
                            let v_25 = env.limit - env.cursor;
                            if !env.in_grouping_b(G_vowel, 97, 601) {
                                break 'lab36;
                            }
                            env.cursor = env.limit - v_25;
                            if i_p3 > env.cursor {
                                break 'lab36;
                            }
                            break 'lab29;
                        }
                        env.cursor = env.limit - v_20;
                        if !r_I(env, context) {
                            break 'lab28;
                        }
                        if !env.eq_s_b(&"n") {
                            break 'lab28;
                        }
                        let v_26 = env.limit - env.cursor;
                        if !r_n_buffer(env, context) {
                            break 'lab28;
                        }
                        env.cursor = env.limit - v_26;
                        if i_p4 > env.cursor {
                            break 'lab28;
                        }
                        break 'lab29;
                    }
                    env.bra = env.cursor;
                    env.slice_del();
                    b_vowel_ending = false;
                    break 'lab17;
                }
                env.cursor = env.limit - v_15;
                env.ket = env.cursor;
                'lab37: loop {
                    let v_27 = env.limit - env.cursor;
                    'lab38: loop {
                        if !env.eq_s_b(&"n") {
                            break 'lab38;
                        }
                        if !r_I(env, context) {
                            break 'lab38;
                        }
                        let v_28 = env.limit - env.cursor;
                        if !env.out_grouping_b(G_vowel, 97, 601) {
                            break 'lab38;
                        }
                        env.cursor = env.limit - v_28;
                        if i_p4 > env.cursor {
                            break 'lab38;
                        }
                        break 'lab37;
                    }
                    env.cursor = env.limit - v_27;
                    if !r_A(env, context) {
                        break 'lab16;
                    }
                    let v_29 = env.limit - env.cursor;
                    if !env.out_grouping_b(G_vowel, 97, 601) {
                        break 'lab16;
                    }
                    env.cursor = env.limit - v_29;
                    if i_p3 > env.cursor {
                        break 'lab16;
                    }
                    break 'lab37;
                }
                env.bra = env.cursor;
                env.slice_del();
                b_vowel_ending = true;
                break 'lab17;
            }
            break 'lab16;
        }
        env.cursor = env.limit - v_14;
        let v_30 = env.limit - env.cursor;
        'lab39: loop {
            'lab40: loop {
                let v_31 = env.limit - env.cursor;
                'lab41: loop {
                    env.ket = env.cursor;
                    'lab42: loop {
                        let v_32 = env.limit - env.cursor;
                        'lab43: loop {
                            if !r_I(env, context) {
                                break 'lab43;
                            }
                            if !env.eq_s_b(&"r") {
                                break 'lab43;
                            }
                            if !r_A(env, context) {
                                break 'lab43;
                            }
                            if !env.eq_s_b(&"l") {
                                break 'lab43;
                            }
                            if i_p2 > env.cursor {
                                break 'lab43;
                            }
                            break 'lab42;
                        }
                        env.cursor = env.limit - v_32;
                        if !r_I(env, context) {
                            break 'lab41;
                        }
                        if !env.eq_s_b(&"s") {
                            break 'lab41;
                        }
                        if i_p3 > env.cursor {
                            break 'lab41;
                        }
                        let v_33 = env.limit - env.cursor;
                        if !env.in_grouping_b(G_vowel, 97, 601) {
                            break 'lab41;
                        }
                        env.cursor = env.limit - v_33;
                        let v_34 = env.limit - env.cursor;
                        'lab44: loop {
                            let v_35 = env.limit - env.cursor;
                            if !env.eq_s_b(&"şüna") {
                                break 'lab44;
                            }
                            env.cursor = env.limit - v_35;
                            break 'lab41;
                        }
                        env.cursor = env.limit - v_34;
                        break 'lab42;
                    }
                    env.bra = env.cursor;
                    env.slice_del();
                    b_vowel_ending = false;
                    break 'lab40;
                }
                env.cursor = env.limit - v_31;
                env.ket = env.cursor;
                if !r_I(env, context) {
                    break 'lab39;
                }
                let v_36 = env.limit - env.cursor;
                if !env.out_grouping_b(G_vowel, 97, 601) {
                    break 'lab39;
                }
                env.cursor = env.limit - v_36;
                if i_p3 > env.cursor {
                    break 'lab39;
                }
                env.bra = env.cursor;
                env.slice_del();
                b_vowel_ending = true;
                break 'lab40;
            }
            break 'lab39;
        }
        env.cursor = env.limit - v_30;
        let v_37 = env.limit - env.cursor;
        'lab45: loop {
            env.ket = env.cursor;
            if !env.eq_s_b(&"r") {
                break 'lab45;
            }
            if !r_A(env, context) {
                break 'lab45;
            }
            if !env.eq_s_b(&"l") {
                break 'lab45;
            }
            if i_p2 > env.cursor {
                break 'lab45;
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab45;
        }
        env.cursor = env.limit - v_37;
        let v_38 = env.limit - env.cursor;
        'lab46: loop {
            env.ket = env.cursor;
            'lab47: loop {
                let v_39 = env.limit - env.cursor;
                'lab48: loop {
                    if !r_A(env, context) {
                        break 'lab48;
                    }
                    break 'lab47;
                }
                env.cursor = env.limit - v_39;
                if !r_I(env, context) {
                    break 'lab46;
                }
                break 'lab47;
            }
            let v_40 = env.limit - env.cursor;
            if !env.out_grouping_b(G_vowel, 97, 601) {
                break 'lab46;
            }
            env.cursor = env.limit - v_40;
            if i_p3 > env.cursor {
                break 'lab46;
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab46;
        }
        env.cursor = env.limit - v_38;
        break 'lab13;
    }
    let v_41 = env.limit - env.cursor;
    'lab49: loop {
        if !b_vowel_ending {
            break 'lab49;
        }
        env.ket = env.cursor;
        if (env.cursor <= env.limit_backward || (env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 121 as u8 && env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 159 as u8)) {
            break 'lab49;
        }

        among_var = env.find_among_b(A_4, context);
        if among_var == 0 {
            break 'lab49;
        }
        env.bra = env.cursor;
        if i_protect > env.cursor {
            break 'lab49;
        }
        let v_42 = env.limit - env.cursor;
        if !env.go_out_grouping_b(G_vowel, 97, 601) {
            break 'lab49;
        }
        env.previous_char();
        if !env.go_out_grouping_b(G_vowel, 97, 601) {
            break 'lab49;
        }
        env.previous_char();
        env.cursor = env.limit - v_42;
        match among_var {
            1 => {
                env.slice_from("q");
            }
            2 => {
                let v_43 = env.limit - env.cursor;
                if !env.in_grouping_b(G_soft_vowel, 105, 601) {
                    break 'lab49;
                }
                env.cursor = env.limit - v_43;
                env.slice_from("k");
            }
            _ => ()
        }
        break 'lab49;
    }
    env.cursor = env.limit - v_41;
    env.cursor = env.limit_backward;
    return true
}
