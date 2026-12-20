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
    i_p5: i32,
    i_p4: i32,
}

static A_0: &'static [Among<Context>; 2] = &[
    Among("qarabağ", -1, -1, None),
    Among("türkiyə", -1, -1, None),
];

static A_1: &'static [Among<Context>; 2] = &[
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

fn r_possible_buffer(env: &mut SnowballEnv, context: &mut Context) -> bool {
    'lab0: loop {
        let v_1 = env.limit - env.cursor;
        'lab1: loop {
            if !env.eq_s_b(&"s") {
                break 'lab1;
            }
            if !env.in_grouping_b(G_vowel, 97, 601) {
                break 'lab1;
            }
            break 'lab0;
        }
        env.cursor = env.limit - v_1;
        'lab2: loop {
            if !env.eq_s_b(&"y") {
                break 'lab2;
            }
            if !env.in_grouping_b(G_vowel, 97, 601) {
                break 'lab2;
            }
            break 'lab0;
        }
        env.cursor = env.limit - v_1;
        if !env.eq_s_b(&"n") {
            return false;
        }
        if !r_n_buffer(env, context) {
            return false;
        }
        break 'lab0;
    }
    return true
}

fn r_R_one(env: &mut SnowballEnv, context: &mut Context) -> bool {
    'lab0: loop {
        let v_1 = env.limit - env.cursor;
        'lab1: loop {
            let v_2 = env.limit - env.cursor;
            if !r_possible_buffer(env, context) {
                break 'lab1;
            }
            env.cursor = env.limit - v_2;
            if context.i_p5 > env.cursor {
                break 'lab1;
            }
            break 'lab0;
        }
        env.cursor = env.limit - v_1;
        let v_3 = env.limit - env.cursor;
        'lab2: loop {
            let v_4 = env.limit - env.cursor;
            if !r_possible_buffer(env, context) {
                break 'lab2;
            }
            env.cursor = env.limit - v_4;
            return false;
        }
        env.cursor = env.limit - v_3;
        if context.i_p4 > env.cursor {
            return false;
        }
        break 'lab0;
    }
    return true
}

fn r_A(env: &mut SnowballEnv, context: &mut Context) -> bool {
    'lab0: loop {
        let v_1 = env.limit - env.cursor;
        'lab1: loop {
            if !env.eq_s_b(&"a") {
                break 'lab1;
            }
            let v_2 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                break 'lab1;
            }
            if !env.in_grouping_b(G_back_vowel, 97, 305) {
                break 'lab1;
            }
            env.cursor = env.limit - v_2;
            break 'lab0;
        }
        env.cursor = env.limit - v_1;
        if !env.eq_s_b(&"ə") {
            return false;
        }
        let v_3 = env.limit - env.cursor;
        if !env.go_out_grouping_b(G_vowel, 97, 601) {
            return false;
        }
        if !env.in_grouping_b(G_front_vowel, 101, 601) {
            return false;
        }
        env.cursor = env.limit - v_3;
        break 'lab0;
    }
    return true
}

fn r_I(env: &mut SnowballEnv, context: &mut Context) -> bool {
    'lab0: loop {
        let v_1 = env.limit - env.cursor;
        'lab1: loop {
            if !env.eq_s_b(&"ı") {
                break 'lab1;
            }
            let v_2 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                break 'lab1;
            }
            if !env.in_grouping_b(G_ai_vowel, 97, 305) {
                break 'lab1;
            }
            env.cursor = env.limit - v_2;
            break 'lab0;
        }
        env.cursor = env.limit - v_1;
        'lab2: loop {
            if !env.eq_s_b(&"i") {
                break 'lab2;
            }
            let v_3 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                break 'lab2;
            }
            if !env.in_grouping_b(G_ei_vowel, 101, 601) {
                break 'lab2;
            }
            env.cursor = env.limit - v_3;
            break 'lab0;
        }
        env.cursor = env.limit - v_1;
        'lab3: loop {
            if !env.eq_s_b(&"u") {
                break 'lab3;
            }
            let v_4 = env.limit - env.cursor;
            if !env.go_out_grouping_b(G_vowel, 97, 601) {
                break 'lab3;
            }
            if !env.in_grouping_b(G_ou_vowel, 111, 117) {
                break 'lab3;
            }
            env.cursor = env.limit - v_4;
            break 'lab0;
        }
        env.cursor = env.limit - v_1;
        if !env.eq_s_b(&"ü") {
            return false;
        }
        let v_5 = env.limit - env.cursor;
        if !env.go_out_grouping_b(G_vowel, 97, 601) {
            return false;
        }
        if !env.in_grouping_b(G_round_front_vowel, 246, 252) {
            return false;
        }
        env.cursor = env.limit - v_5;
        break 'lab0;
    }
    return true
}

pub fn stem(env: &mut SnowballEnv) -> bool {
    let mut context = &mut Context {
        i_p5: 0,
        i_p4: 0,
    };
    let mut among_var;
    let mut b_vowel_ending : bool;
    let mut i_protect : i32;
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
                        let v_4 = env.cursor;
                        'lab6: loop {
                            if !env.eq_s(&"i") {
                                break 'lab6;
                            }
                            env.bra = env.cursor;
                            if !env.eq_s(&"̇") {
                                break 'lab6;
                            }
                            env.ket = env.cursor;
                            env.slice_del();
                            env.cursor = v_4;
                            break 'golab5;
                        }
                        env.cursor = v_4;
                        if env.cursor >= env.limit {
                            break 'lab4;
                        }
                        env.next_char();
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
    let v_5 = env.cursor;
    for _ in 0..2 {
        if !env.go_out_grouping(G_vowel, 97, 601) {
            return false;
        }
        env.next_char();
    }
    env.cursor = v_5;
    'lab7: loop {
        i_p2 = env.limit;
        context.i_p4 = env.limit;
        context.i_p5 = env.limit;
        let v_7 = env.cursor;
        'lab8: loop {
            if !env.hop(2) {
                break 'lab8;
            }
            i_p2 = env.cursor;
            if !env.hop(2) {
                break 'lab8;
            }
            context.i_p4 = env.cursor;
            if env.cursor >= env.limit {
                break 'lab8;
            }
            env.next_char();
            context.i_p5 = env.cursor;
            break 'lab8;
        }
        env.cursor = v_7;
        i_protect = 0;
        let v_8 = env.cursor;
        'lab9: loop {
            if (env.cursor + 7 >= env.limit || (env.current.as_bytes()[(env.cursor + 7) as usize] as u8 != 159 as u8 && env.current.as_bytes()[(env.cursor + 7) as usize] as u8 != 201 as u8)) {
                break 'lab9;
            }

            if env.find_among(A_0, context) == 0 {
                break 'lab9;
            }
            i_protect = env.cursor;
            if i_p2 >= i_protect {
                break 'lab9;
            }
            i_p2 = i_protect;
            if context.i_p4 >= i_protect {
                break 'lab9;
            }
            context.i_p4 = i_protect;
            if context.i_p5 >= i_protect {
                break 'lab9;
            }
            context.i_p5 = i_protect;
            break 'lab9;
        }
        env.cursor = v_8;
        break 'lab7;
    }
    env.limit_backward = env.cursor;
    env.cursor = env.limit;
    'lab10: loop {
        let v_9 = env.limit - env.cursor;
        'lab11: loop {
            env.ket = env.cursor;
            if !env.eq_s_b(&"r") {
                break 'lab11;
            }
            if !r_I(env, context) {
                break 'lab11;
            }
            if !env.eq_s_b(&"d") {
                break 'lab11;
            }
            if i_p2 > env.cursor {
                break 'lab11;
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab11;
        }
        env.cursor = env.limit - v_9;
        let v_10 = env.limit - env.cursor;
        'lab12: loop {
            env.ket = env.cursor;
            'lab13: loop {
                let v_11 = env.limit - env.cursor;
                'lab14: loop {
                    if !env.eq_s_b(&"kı") {
                        break 'lab14;
                    }
                    let v_12 = env.limit - env.cursor;
                    if !env.eq_s_b(&"da") {
                        break 'lab14;
                    }
                    env.cursor = env.limit - v_12;
                    break 'lab13;
                }
                env.cursor = env.limit - v_11;
                if !env.eq_s_b(&"ki") {
                    break 'lab12;
                }
                let v_13 = env.limit - env.cursor;
                if !env.eq_s_b(&"də") {
                    break 'lab12;
                }
                env.cursor = env.limit - v_13;
                break 'lab13;
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab12;
        }
        env.cursor = env.limit - v_10;
        let v_14 = env.limit - env.cursor;
        'lab15: loop {
            'lab16: loop {
                let v_15 = env.limit - env.cursor;
                'lab17: loop {
                    env.ket = env.cursor;
                    'lab18: loop {
                        let v_16 = env.limit - env.cursor;
                        'lab19: loop {
                            if !env.eq_s_b(&"n") {
                                break 'lab19;
                            }
                            if !r_A(env, context) {
                                break 'lab19;
                            }
                            if !env.eq_s_b(&"nd") {
                                break 'lab19;
                            }
                            break 'lab18;
                        }
                        env.cursor = env.limit - v_16;
                        'lab20: loop {
                            if !r_A(env, context) {
                                break 'lab20;
                            }
                            if !env.eq_s_b(&"nd") {
                                break 'lab20;
                            }
                            break 'lab18;
                        }
                        env.cursor = env.limit - v_16;
                        'lab21: loop {
                            if !env.eq_s_b(&"n") {
                                break 'lab21;
                            }
                            if !r_I(env, context) {
                                break 'lab21;
                            }
                            if !env.eq_s_b(&"n") {
                                break 'lab21;
                            }
                            break 'lab18;
                        }
                        env.cursor = env.limit - v_16;
                        'lab22: loop {
                            if !r_A(env, context) {
                                break 'lab22;
                            }
                            if !env.eq_s_b(&"n") {
                                break 'lab22;
                            }
                            break 'lab18;
                        }
                        env.cursor = env.limit - v_16;
                        if !r_I(env, context) {
                            break 'lab17;
                        }
                        if !env.eq_s_b(&"n") {
                            break 'lab17;
                        }
                        break 'lab18;
                    }
                    env.bra = env.cursor;
                    let v_17 = env.limit - env.cursor;
                    'lab23: loop {
                        let v_18 = env.limit - env.cursor;
                        'lab24: loop {
                            if !r_I(env, context) {
                                break 'lab24;
                            }
                            if !env.eq_s_b(&"r") {
                                break 'lab24;
                            }
                            if !r_A(env, context) {
                                break 'lab24;
                            }
                            if !env.eq_s_b(&"l") {
                                break 'lab24;
                            }
                            break 'lab23;
                        }
                        env.cursor = env.limit - v_18;
                        if !r_I(env, context) {
                            break 'lab17;
                        }
                        'lab25: loop {
                            let v_19 = env.limit - env.cursor;
                            'lab26: loop {
                                if !env.eq_s_b(&"s") {
                                    break 'lab26;
                                }
                                let v_20 = env.limit - env.cursor;
                                if !env.in_grouping_b(G_vowel, 97, 601) {
                                    break 'lab26;
                                }
                                env.cursor = env.limit - v_20;
                                break 'lab25;
                            }
                            env.cursor = env.limit - v_19;
                            let v_21 = env.limit - env.cursor;
                            if !env.out_grouping_b(G_vowel, 97, 601) {
                                break 'lab17;
                            }
                            env.cursor = env.limit - v_21;
                            break 'lab25;
                        }
                        if i_p2 > env.cursor {
                            break 'lab17;
                        }
                        break 'lab23;
                    }
                    env.cursor = env.limit - v_17;
                    env.slice_del();
                    b_vowel_ending = false;
                    break 'lab16;
                }
                env.cursor = env.limit - v_15;
                'lab27: loop {
                    env.ket = env.cursor;
                    'lab28: loop {
                        let v_22 = env.limit - env.cursor;
                        'lab29: loop {
                            if !env.eq_s_b(&"n") {
                                break 'lab29;
                            }
                            if !r_A(env, context) {
                                break 'lab29;
                            }
                            if !env.eq_s_b(&"d") {
                                break 'lab29;
                            }
                            if i_p2 > env.cursor {
                                break 'lab29;
                            }
                            break 'lab28;
                        }
                        env.cursor = env.limit - v_22;
                        'lab30: loop {
                            if !r_A(env, context) {
                                break 'lab30;
                            }
                            if !env.eq_s_b(&"d") {
                                break 'lab30;
                            }
                            if i_p2 > env.cursor {
                                break 'lab30;
                            }
                            break 'lab28;
                        }
                        env.cursor = env.limit - v_22;
                        'lab31: loop {
                            if !r_A(env, context) {
                                break 'lab31;
                            }
                            if !env.eq_s_b(&"l") {
                                break 'lab31;
                            }
                            'lab32: loop {
                                let v_23 = env.limit - env.cursor;
                                'lab33: loop {
                                    if !env.eq_s_b(&"y") {
                                        break 'lab33;
                                    }
                                    let v_24 = env.limit - env.cursor;
                                    if !env.in_grouping_b(G_vowel, 97, 601) {
                                        break 'lab33;
                                    }
                                    env.cursor = env.limit - v_24;
                                    if context.i_p4 > env.cursor {
                                        break 'lab33;
                                    }
                                    break 'lab32;
                                }
                                env.cursor = env.limit - v_23;
                                let v_25 = env.limit - env.cursor;
                                if !env.out_grouping_b(G_vowel, 97, 601) {
                                    break 'lab31;
                                }
                                env.cursor = env.limit - v_25;
                                if context.i_p4 > env.cursor {
                                    break 'lab31;
                                }
                                break 'lab32;
                            }
                            break 'lab28;
                        }
                        env.cursor = env.limit - v_22;
                        'lab34: loop {
                            if !env.eq_s_b(&"n") {
                                break 'lab34;
                            }
                            if !r_I(env, context) {
                                break 'lab34;
                            }
                            if !env.eq_s_b(&"n") {
                                break 'lab34;
                            }
                            let v_26 = env.limit - env.cursor;
                            if !r_n_buffer(env, context) {
                                break 'lab34;
                            }
                            env.cursor = env.limit - v_26;
                            if context.i_p4 > env.cursor {
                                break 'lab34;
                            }
                            break 'lab28;
                        }
                        env.cursor = env.limit - v_22;
                        'lab35: loop {
                            if !r_A(env, context) {
                                break 'lab35;
                            }
                            if !env.eq_s_b(&"y") {
                                break 'lab35;
                            }
                            let v_27 = env.limit - env.cursor;
                            if !env.in_grouping_b(G_vowel, 97, 601) {
                                break 'lab35;
                            }
                            env.cursor = env.limit - v_27;
                            if context.i_p4 > env.cursor {
                                break 'lab35;
                            }
                            break 'lab28;
                        }
                        env.cursor = env.limit - v_22;
                        if !r_I(env, context) {
                            break 'lab27;
                        }
                        if !env.eq_s_b(&"n") {
                            break 'lab27;
                        }
                        let v_28 = env.limit - env.cursor;
                        if !r_n_buffer(env, context) {
                            break 'lab27;
                        }
                        env.cursor = env.limit - v_28;
                        if context.i_p4 > env.cursor {
                            break 'lab27;
                        }
                        break 'lab28;
                    }
                    env.bra = env.cursor;
                    env.slice_del();
                    b_vowel_ending = false;
                    break 'lab16;
                }
                env.cursor = env.limit - v_15;
                env.ket = env.cursor;
                'lab36: loop {
                    let v_29 = env.limit - env.cursor;
                    'lab37: loop {
                        if !env.eq_s_b(&"n") {
                            break 'lab37;
                        }
                        if !r_I(env, context) {
                            break 'lab37;
                        }
                        let v_30 = env.limit - env.cursor;
                        if !env.out_grouping_b(G_vowel, 97, 601) {
                            break 'lab37;
                        }
                        env.cursor = env.limit - v_30;
                        if context.i_p4 > env.cursor {
                            break 'lab37;
                        }
                        break 'lab36;
                    }
                    env.cursor = env.limit - v_29;
                    if !r_A(env, context) {
                        break 'lab15;
                    }
                    let v_31 = env.limit - env.cursor;
                    if !env.out_grouping_b(G_vowel, 97, 601) {
                        break 'lab15;
                    }
                    env.cursor = env.limit - v_31;
                    if !r_R_one(env, context) {
                        break 'lab15;
                    }
                    break 'lab36;
                }
                env.bra = env.cursor;
                env.slice_del();
                b_vowel_ending = true;
                break 'lab16;
            }
            break 'lab15;
        }
        env.cursor = env.limit - v_14;
        let v_32 = env.limit - env.cursor;
        'lab38: loop {
            'lab39: loop {
                let v_33 = env.limit - env.cursor;
                'lab40: loop {
                    env.ket = env.cursor;
                    'lab41: loop {
                        let v_34 = env.limit - env.cursor;
                        'lab42: loop {
                            if !r_I(env, context) {
                                break 'lab42;
                            }
                            if !env.eq_s_b(&"r") {
                                break 'lab42;
                            }
                            if !r_A(env, context) {
                                break 'lab42;
                            }
                            if !env.eq_s_b(&"l") {
                                break 'lab42;
                            }
                            if i_p2 > env.cursor {
                                break 'lab42;
                            }
                            break 'lab41;
                        }
                        env.cursor = env.limit - v_34;
                        if !r_I(env, context) {
                            break 'lab40;
                        }
                        if !env.eq_s_b(&"s") {
                            break 'lab40;
                        }
                        let v_35 = env.limit - env.cursor;
                        if !env.in_grouping_b(G_vowel, 97, 601) {
                            break 'lab40;
                        }
                        env.cursor = env.limit - v_35;
                        let v_36 = env.limit - env.cursor;
                        'lab43: loop {
                            let v_37 = env.limit - env.cursor;
                            if !env.eq_s_b(&"şüna") {
                                break 'lab43;
                            }
                            env.cursor = env.limit - v_37;
                            break 'lab40;
                        }
                        env.cursor = env.limit - v_36;
                        if context.i_p4 > env.cursor {
                            break 'lab40;
                        }
                        break 'lab41;
                    }
                    env.bra = env.cursor;
                    env.slice_del();
                    b_vowel_ending = false;
                    break 'lab39;
                }
                env.cursor = env.limit - v_33;
                env.ket = env.cursor;
                if !r_I(env, context) {
                    break 'lab38;
                }
                let v_38 = env.limit - env.cursor;
                if !env.out_grouping_b(G_vowel, 97, 601) {
                    break 'lab38;
                }
                env.cursor = env.limit - v_38;
                if !r_R_one(env, context) {
                    break 'lab38;
                }
                env.bra = env.cursor;
                env.slice_del();
                b_vowel_ending = true;
                break 'lab39;
            }
            break 'lab38;
        }
        env.cursor = env.limit - v_32;
        let v_39 = env.limit - env.cursor;
        'lab44: loop {
            env.ket = env.cursor;
            if !env.eq_s_b(&"r") {
                break 'lab44;
            }
            if !r_A(env, context) {
                break 'lab44;
            }
            if !env.eq_s_b(&"l") {
                break 'lab44;
            }
            if i_p2 > env.cursor {
                break 'lab44;
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab44;
        }
        env.cursor = env.limit - v_39;
        let v_40 = env.limit - env.cursor;
        'lab45: loop {
            env.ket = env.cursor;
            'lab46: loop {
                let v_41 = env.limit - env.cursor;
                'lab47: loop {
                    if !r_A(env, context) {
                        break 'lab47;
                    }
                    break 'lab46;
                }
                env.cursor = env.limit - v_41;
                if !r_I(env, context) {
                    break 'lab45;
                }
                break 'lab46;
            }
            let v_42 = env.limit - env.cursor;
            if !env.out_grouping_b(G_vowel, 97, 601) {
                break 'lab45;
            }
            env.cursor = env.limit - v_42;
            if !r_R_one(env, context) {
                break 'lab45;
            }
            env.bra = env.cursor;
            env.slice_del();
            b_vowel_ending = false;
            break 'lab45;
        }
        env.cursor = env.limit - v_40;
        break 'lab10;
    }
    let v_43 = env.limit - env.cursor;
    'lab48: loop {
        if !b_vowel_ending {
            break 'lab48;
        }
        env.ket = env.cursor;
        if (env.cursor <= env.limit_backward || (env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 121 as u8 && env.current.as_bytes()[(env.cursor - 1) as usize] as u8 != 159 as u8)) {
            break 'lab48;
        }

        among_var = env.find_among_b(A_1, context);
        if among_var == 0 {
            break 'lab48;
        }
        env.bra = env.cursor;
        if i_protect > env.cursor {
            break 'lab48;
        }
        let v_44 = env.limit - env.cursor;
        if !env.go_out_grouping_b(G_vowel, 97, 601) {
            break 'lab48;
        }
        env.previous_char();
        if !env.go_out_grouping_b(G_vowel, 97, 601) {
            break 'lab48;
        }
        env.previous_char();
        env.cursor = env.limit - v_44;
        match among_var {
            1 => {
                env.slice_from("q");
            }
            2 => {
                let v_45 = env.limit - env.cursor;
                if !env.in_grouping_b(G_soft_vowel, 105, 601) {
                    break 'lab48;
                }
                env.cursor = env.limit - v_45;
                env.slice_from("k");
            }
            _ => ()
        }
        break 'lab48;
    }
    env.cursor = env.limit - v_43;
    env.cursor = env.limit_backward;
    return true
}
