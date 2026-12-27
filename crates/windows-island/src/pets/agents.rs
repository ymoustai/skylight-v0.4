//! Chibi VALORANT agents. Each has its own silhouette, face, outfit and
//! signature move, drawn on the same rig as the other pets.
//!
//! Letters: s skin, h hair, H hair shade, j outfit, J outfit shade, x accent,
//! y second accent, a sleeves or bare arms, d boots, w white, k black.
//! `c` is what shows of the head from behind.

use super::{Agent, Air, Eye, Ink, Look, Mouth, Nose, Part, Paw, Pose, DARK, HAPPY, PLAIN, WHITE};

/// How the eyes are drawn.
#[derive(Clone, Copy)]
pub(super) enum Eyes {
    Usual,
    /// Ordinary eyes with a coloured rim below.
    Iris(Ink),
    /// Two different colours.
    Odd(Ink, Ink),
    /// Lit from within, without whites.
    Glow(Ink),
    /// Omen's three slits on each side.
    Slits(Ink),
    /// KAY/O's single screen.
    Visor(Ink),
    /// Cypher's lenses, one big and one small.
    Lenses(Ink),
}

/// A part and where it goes, from the top left corner of the face.
pub(super) type Extra = (i32, i32, Part);

const ARMS: [Part; 3] = [&["aa"], &["aa", "aa"], &["aa", "aa", "aa"]];
const BACK: [Part; 3] = [&["..jjjjj.."], &[".jjjjjjj."], &["jjjjjjjjj"]];
const BOOTS: Part = &["ddd", "ddd"];
const LYING: &[(i32, Option<i32>, bool, Part)] = &[(15, None, true, BOOTS)];

/// What an agent does while idle.
#[derive(Clone, Copy)]
pub(super) enum Move {
    Float,
    Punch,
    Salute,
    Flourish,
    Peek,
    Prowl,
    Sway,
    Dash,
    Bop,
    Calm,
    Stomp,
}

/// Where the thing that goes with the move travels.
#[derive(Clone, Copy)]
pub(super) enum Path {
    Orbit,
    Rise,
    Toss,
    Pulse,
    Scurry,
    Fall,
    Flank,
}

struct Kit {
    look: Look,
    about: &'static str,
    tint: Ink,
    moves: (Move, Path, Part, Ink),
}

macro_rules! kit {
    ($about:literal, $tint:expr, $moves:expr, $inks:expr, $eyes:expr, $nose:expr, $cheeks:expr,
     face: $face:expr, body: $body:expr, behind: $behind:expr, front: $front:expr) => {
        Kit {
            about: $about,
            tint: $tint,
            moves: $moves,
            look: Look {
                inks: $inks,
                face: $face,
                body: $body,
                nose: $nose,
                arm: ARMS,
                back: BACK,
                lying: LYING,
                eyes: $eyes,
                cheeks: $cheeks,
                behind: $behind,
                front: $front,
                ..PLAIN
            },
        }
    };
}

fn kit(agent: Agent) -> Kit {
    use Agent::*;
    use Eyes::*;
    use Move::*;
    use Path::*;
    const SMILE: Nose = Nose::Dot(0x9a5a52);
    const NONE: Nose = Nose::Hidden;
    match agent {
        // Updo with a gold band, gold forehead mark and one golden arm.
        Astra => kit!("Cosmic controller with stars in her hands", 0xa45ad6, (Float, Orbit, &[".a.", "awa", ".a."], 0xd9a0ff),
            &[('s', 0x8a5538), ('h', 0x2b1c33), ('H', 0x4a2d5c), ('x', 0xf0b83c), ('y', 0xa45ad6), ('j', 0x3a2660), ('J', 0x2a1a48), ('a', 0xf0b83c), ('d', 0x2a1a48), ('c', 0x2b1c33)],
            Iris(0xc77dff), SMILE, false,
            face: [&["..hhhhhhhh.."], &[".xxxxxxxxxx."], &["hhhssxxsshhh"], &["hssssssssssh"], &["xssssssssssx"], &["xssssssssssx"], &["sssssssssss."], &[".ssssssssss."]],
            body: [&["ayjxxjyj"], &["jjyjjyjj"]], behind: &[(3, -3, &[".hhhh.", "hHhhHh", "hhHHhh"])], front: &[]),
        // Swept ginger hair, a huge beard and big mechanical fists.
        Breach => kit!("Bionic arms, very large personality", 0xf08a2c, (Punch, Flank, &["aaa", "awa", "aaa"], 0xffa52c),
            &[('s', 0xf0b896), ('h', 0xc65a24), ('H', 0xe8792f), ('j', 0x4a4f58), ('J', 0x30343c), ('x', 0xff9a2c), ('a', 0x9aa4b0), ('d', 0x30343c), ('c', 0xc65a24)],
            Usual, SMILE, false,
            face: [&["...HHHHHHH.."], &[".HHHHHHHHHh."], &["hhhhhhhhhshh"], &["hssssssssssh"], &["ssssssssssss"], &["ssssssssssss"], &["hhhssssssshh"], &["hhhhhhhhhhhh"]],
            body: [&["xjhhhhjx"], &["xjjhhjjx"]], behind: &[(-3, 8, &["xxx", "aaa", "aaa", "xax"]), (12, 8, &["xxx", "aaa", "aaa", "xax"])], front: &[(2, 8, &["hhhhhhhh", ".hhhhhh."])]),
        // Orange beret, grey-flecked beard and headset.
        Brimstone => kit!("The commander, beacon always ready", 0xe0712a, (Salute, Fall, &["a", "a", "w"], 0xff8a2a),
            &[('s', 0xd9a07a), ('h', 0x6b5648), ('H', 0xa59a90), ('x', 0xe0712a), ('y', 0xf59a3c), ('j', 0x56603e), ('J', 0x3c4430), ('a', 0x56603e), ('d', 0x33291f), ('k', 0x23232a), ('c', 0x6b5648)],
            Usual, SMILE, false,
            face: [&["..xxxxxxxx.."], &[".xxyyyyxxxxx"], &["xxxxxxxxxxxx"], &["hssssssssssh"], &["ssssssssssss"], &["ssssssssssss"], &["hhsssssssshh"], &[".hhhHHHHhhh."]],
            body: [&["jjkHHkjj"], &["yjkjjkjy"]], behind: &[(3, -1, &["xxxxxxx"])], front: &[(-1, 3, &["k", "k", "k"]), (0, 6, &["kkk"])]),
        // Slicked-back hair, spectacles, tailored waistcoat.
        Chamber => kit!("Impeccably dressed, never without a card", 0xd9b25a, (Flourish, Toss, &["aaa", "awa", "awa", "aaa"], 0xe8c268),
            &[('s', 0xe8b48c), ('h', 0x2e1f18), ('H', 0x5a3b28), ('x', 0xe0b550), ('j', 0x2f3548), ('J', 0x1e2230), ('w', WHITE), ('a', 0xf2efe8), ('d', 0x1b1b22), ('k', 0x1b1b22), ('c', 0x2e1f18)],
            Usual, SMILE, false,
            face: [&["...hhhhhhhh."], &["..hHHHHHHhhh"], &[".hHhhhhhhhhh"], &["hhssssssssHh"], &["hsssssssssss"], &["ssssssssssss"], &["sssssssssss."], &[".sshhhhhhss."]],
            body: [&["ajwkkwja"], &["ajjxxjja"]], behind: &[], front: &[(1, 5, &["xxxx..xxxx"]), (0, 3, &["x", "x"]), (11, 3, &["x", "x"]), (5, 3, &["xx"])]),
        // White fedora, sealed mask, one bright lens, long coat.
        Cypher => kit!("Sees everything, says little", 0x55d8ea, (Peek, Pulse, &["a.a", ".w.", "a.a"], 0x6ae6f5),
            &[('s', 0x3a3a42), ('h', 0xe9e2d2), ('H', 0xb9b09c), ('x', 0x3b3b45), ('j', 0xcfc6b2), ('J', 0x9c937f), ('a', 0xcfc6b2), ('d', 0x45403a), ('k', 0x25252c), ('c', 0x9c937f)],
            Lenses(0x6ae6f5), NONE, false,
            face: [&["..hhhhhhhh.."], &["..hxxxxxxh.."], &["HhhhhhhhhhhH"], &["kkkkkkkkkkkk"], &["jkkkkkkkkkkj"], &["jkkkkkkkkkkj"], &["jjkkssskkkjj"], &[".jjkssskkjj."]],
            body: [&["JjkkkkjJ"], &["JjjkkjjJ"]], behind: &[(3, -2, &["hhhhhh", "hhHHhh"]), (-2, 2, &["hhhhhhhhhhhhhhhh"])], front: &[]),
        // Platinum braid over one shoulder, blue kit, metal arm.
        Deadlock => kit!("Norwegian steel, nanowire at the ready", 0x8fd0ee, (Stomp, Flank, &["a..", ".a.", "..a", ".a.", "a.."], 0xbfeaff),
            &[('s', 0xf4cbb0), ('h', 0xf1e6c8), ('H', 0xcdbd93), ('x', 0x8fd0ee), ('j', 0x3c5a7a), ('J', 0x2a3f58), ('a', 0x9fb2c4), ('d', 0x232c38), ('c', 0xf1e6c8)],
            Iris(0x6fc4ee), SMILE, true,
            face: [&["...hhhhhh..."], &["..hhhhhhhhh."], &[".hhhHhhhhhhh"], &["hhssssssHhhh"], &["hsssssssssHh"], &["sssssssssssh"], &["ssssssssssH."], &[".ssssssssss."]],
            body: [&["ajxjjxhj"], &["ajjjjjHj"]], behind: &[(9, 3, &["hhh", "hhh", ".Hh"])], front: &[(9, 7, &["hH", "Hh", "hH", "Hh", ".x"])]),
        // Messy black hair with a white streak, mismatched eyes, long coat.
        Fade => kit!("Nightmares follow where she looks", 0x8a7ab8, (Prowl, Orbit, &[".aaa.", "awkwa", ".aaa."], 0xa08cd8),
            &[('S', 0xc99a80), ('s', 0xe2b398), ('h', 0x1d1a24), ('H', 0x3a3348), ('x', 0xf2f0f6), ('j', 0x2b2733), ('J', 0x1a1720), ('y', 0x8a7ab8), ('a', 0x2b2733), ('d', 0x15131a), ('c', 0x1d1a24)],
            Odd(0x8fe8f0, 0xb06a3c), SMILE, false,
            face: [&["h..hhhhhh.h."], &["hhhhhhhhhhhh"], &["hhhhhhxxhhhh"], &["hsssssshxxhh"], &["hssssssssshh"], &["hssssssssssh"], &["hsssssssssSh"], &["h.ssssssss.h"]],
            body: [&["jyJJJJyj"], &["jJjyyjJj"]], behind: &[(-1, 3, &["hhhhhhhhhhhhhh", "hhhhhhhhhhhhhh", "hhhhhhhhhhhhhh", "hhhhhhhhhhhhhh", "hh..........hh", "hh..........hh", "h............h"])], front: &[]),
        // Green undercut quiff, hoodie, and Wingman-yellow trim.
        Gekko => kit!("Never travels without his little crew", 0x86d63c, (Bop, Scurry, &[".aaa.", "akaka", "aaaaa", ".a.a."], 0xd8ee3a),
            &[('s', 0xc68a64), ('h', 0x7ed63c), ('H', 0x4f9a2a), ('x', 0xff8fb0), ('y', 0xd8ee3a), ('j', 0x4c5aa8), ('J', 0x353f7a), ('a', 0x4c5aa8), ('d', 0x2a2a38), ('k', 0x23232a), ('c', 0x4f9a2a)],
            Usual, SMILE, true,
            face: [&["....hhhhhhh."], &["..hhhhhhhhhh"], &[".HHhhhhhhhh."], &["HHssssssshh."], &["Hsssssssssh."], &["ssssssssssss"], &["ssssssssssss"], &[".ssssssssss."]],
            body: [&["JyjJJjyJ"], &["jjyyyyjj"]], behind: &[(5, -2, &["..hhhhh", "hhhhhh."])], front: &[]),
        // Swept-back dark hair tied up, full beard, teal armlets.
        Harbor => kit!("Commands the tide from Mumbai", 0x2fb8b0, (Sway, Flank, &["..a..", ".awa.", "aaaaa"], 0x3fd8d0),
            &[('s', 0xa8704c), ('h', 0x17181f), ('H', 0x343648), ('x', 0xe0b550), ('y', 0x2fb8b0), ('j', 0x1f4c58), ('J', 0x14333c), ('a', 0xa8704c), ('d', 0x15232a), ('c', 0x17181f)],
            Usual, SMILE, false,
            face: [&["...hhhhhhh.."], &[".hhHHHHhhhh."], &["hhhhhhhhhhhh"], &["hhsssssssshh"], &["hsssssssssss"], &["ssssssssssss"], &["hhsshhhhsshh"], &[".hhhhhhhhhh."]],
            body: [&["yjxjjxjy"], &["jyjxxjyj"]], behind: &[(4, -2, &[".hhh.", "hhhhh"]), (11, 2, &["hh", "hh", ".h"])], front: &[]),
        // Very long pale pink hair, black outfit, floating pink shards.
        Hush => kit!("Moves things without lifting a finger", 0xff7ac8, (Float, Rise, &[".a.", "aa.", "awa", ".a."], 0xff6ec7),
            &[('s', 0xf8d4c4), ('h', 0xf6cbe4), ('H', 0xc99ae0), ('x', 0xff5fbe), ('j', 0x24202c), ('J', 0x15131b), ('a', 0x24202c), ('d', 0x15131b), ('c', 0xf6cbe4)],
            Glow(0xff4fb4), SMILE, true,
            face: [&["..hhhhhhhh.."], &[".hhhhhhhhhh."], &["hhhhhHhhhhhh"], &["hhssssssshhh"], &["hhsssssssshh"], &["hhsssssssshh"], &["hHssssssssHh"], &["hH.ssssss.Hh"]],
            body: [&["jJjxxjJj"], &["jjxJJxjj"]], behind: &[(-2, 3, &["hhhhhhhhhhhhhhhh", "hhhhhhhhhhhhhhhh", "hhhhhhhhhhhhhhhh", "hhhhhhhhhhhhhhhh", "hhh..........hhh", "hHh..........hHh", "hHh..........hHh", "HH............HH", "H..............H"])], front: &[]),
        // Dark parted fringe, half mask, purple jacket, shield orb.
        Iso => kit!("Locked in, shield up", 0x9a78ff, (Calm, Orbit, &[".aaa.", "a...a", "a.w.a", "a...a", ".aaa."], 0xb090ff),
            &[('s', 0xeec3a4), ('h', 0x1c1a2a), ('H', 0x5b46a8), ('x', 0xa080ff), ('j', 0x4a3a86), ('J', 0x2e2458), ('a', 0x2e2458), ('d', 0x1a1730), ('k', 0x23222e), ('c', 0x1c1a2a)],
            Iris(0xa080ff), NONE, false,
            face: [&["..hhhhhhh..."], &[".hhhhhhhhhh."], &["hhhhhhsshHHh"], &["hhhsssssssHh"], &["hhssssssssss"], &["hsssssssssss"], &["kkkkkxxkkkkk"], &[".kkkkkkkkkk."]],
            body: [&["jJkxxkJj"], &["jJJkkJJj"]], behind: &[], front: &[]),
        // White bob with a short tail, blue scarf, knives.
        Jett => kit!("Light on her feet, knives to spare", 0x8cc8f0, (Dash, Toss, &["w..", ".w.", "..a", "..a"], 0x5a9ad0),
            &[('s', 0xf2c8ac), ('h', 0xf4f8ff), ('H', 0xc4d4ea), ('x', 0x5ab0ea), ('j', 0x2f4668), ('J', 0x1f2f48), ('y', 0xeff6ff), ('a', 0x6fa8d8), ('d', 0x1f2f48), ('w', WHITE), ('c', 0xc4d4ea)],
            Iris(0x6ab8f0), SMILE, true,
            face: [&["...hhhhhh..."], &[".hhhhhhhhhh."], &["hhhhhhhHhhhh"], &["hhhssssssHhh"], &["hhsssssssshh"], &["Hhsssssssshh"], &["HssssssssssH"], &[".xxxxxxxxxx."]],
            body: [&["xxxxxxjj"], &["jyjjjjyj"]], behind: &[(10, -1, &["..hh.", ".hhhH", "hhhHH", "hh.H."]), (-1, 3, &["h............h", "h............h", "h............h"])], front: &[(9, 8, &["xx", ".x", ".x"])]),
        // A robot: boxy head, one screen, antenna, orange plates.
        KayO => kit!("Suppression unit. No smiling recorded", 0xff9a3c, (Stomp, Pulse, &["aaaaa", "a...a", "a...a", "a...a", "aaaaa"], 0x6fd8ff),
            &[('s', 0xc9d2dc), ('h', 0x8a98a8), ('H', 0x5a6676), ('x', 0xff9a3c), ('j', 0x4a5666), ('J', 0x2f3844), ('a', 0x8a98a8), ('d', 0x2f3844), ('k', 0x1b222c), ('c', 0x8a98a8)],
            Visor(0x7fe4ff), NONE, false,
            face: [&["hhhhhhhhhhhh"], &["hssssxxssssh"], &["hssssssssssh"], &["kkkkkkkkkkkk"], &["kkkkkkkkkkkk"], &["kkkkkkkkkkkk"], &["HssHssssHssH"], &[".HHHHHHHHHH."]],
            body: [&["xhhkkhhx"], &["xJhxxhJx"]], behind: &[(5, -4, &["x.", "h.", "hh", "hh"]), (-2, 3, &["HH", "xx", "HH"]), (12, 3, &["HH", "xx", "HH"])], front: &[]),
        // Yellow beanie, round glasses, brown bob, yellow jacket.
        Killjoy => kit!("Genius, with a robot for everything", 0xf2cf2a, (Bop, Scurry, &["..a..", ".aaa.", "aawaa", "a...a"], 0xf2cf2a),
            &[('s', 0xf2c6a8), ('h', 0x5a3826), ('H', 0x7a5038), ('x', 0xf6d22c), ('y', 0xd8a81a), ('j', 0xf0c424), ('J', 0xb89214), ('a', 0xf0c424), ('d', 0x3a3a42), ('k', 0x2a2a34), ('c', 0x5a3826)],
            Usual, SMILE, true,
            face: [&["..xxxxxxxx.."], &[".xxxxxxxxxx."], &["yyyyyyyyyyyy"], &["hhssssssshhh"], &["hssssssssssh"], &["hssssssssssh"], &["hHssssssssHh"], &["hHssssssssHh"]],
            body: [&["jJkkkkJj"], &["jjJjjJjj"]], behind: &[(3, -2, &[".xxxx.", "xxxxxx"])], front: &[(0, 2, &[".kkkkk..kkkkk.", "k.....kk.....k", "k.....k......k", "k.....k......k", ".kkkk....kkkk."])]),
        // Brown tousled hair under an orange hood, glowing palm.
        Miks => kit!("Drops the beat, lifts the squad", 0xff9430, (Bop, Rise, &[".aa", ".a.", "aa.", "aa."], 0xffc23c),
            &[('w', WHITE), ('k', DARK), ('s', 0xd9a07a), ('h', 0x6b4426), ('H', 0x8a5a34), ('x', 0xff8a24), ('y', 0xffd23c), ('j', 0xf08a24), ('J', 0xb85f14), ('a', 0xd9a07a), ('d', 0x26304c), ('c', 0xb85f14)],
            Usual, SMILE, true,
            face: [&["..xxxxxxxx.."], &[".xxyyyyyyxx."], &["xxhhHhHhhhxx"], &["xhssssssshHx"], &["xssssssssssx"], &["xssssssssssx"], &["xJssssssssJx"], &["JJ.ssssss.JJ"]],
            body: [&["ajyxxyja"], &["ajjyyjja"]], behind: &[], front: &[(1, 8, &["J.w.kk.w.J"])]),
        // Two blue tails with yellow streaks, sporty jacket.
        Neon => kit!("Fully charged, cannot sit still", 0x3fa8ff, (Dash, Flank, &["..a", ".a.", "aaa", ".a.", "a.."], 0xffe13c),
            &[('S', 0xcf9c80), ('s', 0xeebb9c), ('h', 0x2f7ae0), ('H', 0x1f52a8), ('x', 0xffdf3a), ('j', 0x27336a), ('J', 0x1a2248), ('a', 0x2f7ae0), ('d', 0xffdf3a), ('c', 0x2f7ae0)],
            Iris(0x5ac8ff), SMILE, true,
            face: [&["..hhhhhhhh.."], &[".hhhhxhhhhh."], &["hhhhxhhhhhhh"], &["hhssxssssshh"], &["hsssssssssSh"], &["ssssssssssss"], &["ssssssssssss"], &[".ssssssssss."]],
            body: [&["jxjxxjxj"], &["jjxjjxjj"]], behind: &[(-4, 0, &[".xx.", "hhhh", "hhhh", "hhh.", "Hhh.", "Hh..", "H..."]), (12, 0, &[".xx.", "hhhh", "hhhh", ".hhh", ".hhH", "..hH", "...H"])], front: &[]),
        // A deep hood, nothing inside but blue slits, ragged cloak.
        Omen => kit!("Steps out of the shadow, then back in", 0x6a7cff, (Prowl, Rise, &[".a.a", "a.a.", ".aa.", "aa.."], 0x7a6ae0),
            &[('s', 0x14142a), ('h', 0x3b3a66), ('H', 0x55528c), ('x', 0x8a90ff), ('y', 0xb43c50), ('j', 0x2c2b4c), ('J', 0x1c1b34), ('a', 0x3b3a66), ('d', 0x17162a), ('c', 0x3b3a66)],
            Slits(0x8ab4ff), NONE, false,
            face: [&[".....HH....."], &["...HHhhHH..."], &[".HHhhhhhhHH."], &["HhhssssssshH"], &["hhsssssssshh"], &["hhsssssssshh"], &["hhhsssssshhh"], &["hhhhsssshhhh"]],
            body: [&["hjyxxyjh"], &["jJjyyjJj"]], behind: &[(4, -3, &["..HH", ".Hhh", "Hhhh"]), (-2, 5, &["hhhhhhhhhhhhhhhh", "hhhhhhhhhhhhhhhh", "hhh..........hhh", "hh............hh", "h.h..........h.h"])], front: &[]),
        // Black top-knot curls with blond tips, fiery jacket.
        Phoenix => kit!("Hot-headed in every sense", 0xff8a1c, (Flourish, Rise, &["..a..", ".aa..", "aawa.", "awwaa", ".aaa."], 0xff7a1a),
            &[('k', DARK), ('s', 0x8d5a3b), ('h', 0x1c1612), ('H', 0xe8a83c), ('x', 0xff7a1a), ('w', WHITE), ('j', 0xeeeae2), ('J', 0xb8b2a6), ('a', 0x2a2a32), ('d', 0xff7a1a), ('c', 0x1c1612)],
            Iris(0xffa42c), SMILE, false,
            face: [&["..HhHHHhHH.."], &[".hhhhhhhhhh."], &["hhhhhhhhhhhh"], &["hhsssssssshh"], &["ssssssssssss"], &["ssssssssssss"], &["ssssssssssss"], &[".ssssssssss."]],
            body: [&["jxakkaxj"], &["jjxaaxjj"]], behind: &[(2, -3, &[".H..H.H.", "HhHHhHhH", "hhhhhhhh"])], front: &[]),
        // Big curly puff in a bandana, headphones, demolition vest.
        Raze => kit!("Brazilian boom with a Boom Bot", 0xff9a2c, (Stomp, Toss, &[".w.", "aaa", "aaa", ".a."], 0xff8a2a),
            &[('s', 0xa96c46), ('h', 0x33211a), ('H', 0x5a382a), ('x', 0xff8a24), ('y', 0x3fbfa8), ('j', 0x5f7a3a), ('J', 0x425628), ('a', 0xa96c46), ('d', 0x3a2a20), ('c', 0x33211a)],
            Usual, SMILE, true,
            face: [&["..xxxxxxxx.."], &[".xyxxyxxyxx."], &["hhhhhhhhhhhh"], &["hhsssssssshh"], &["ssssssssssss"], &["ssssssssssss"], &["ssssssssssss"], &[".ssssssssss."]],
            body: [&["ayxjjxya"], &["jjyxxyjj"]], behind: &[(1, -4, &["..hHhh.h..", ".hhhhHhhh.", "hHhhhhhhHh", "hhhhHhhhhh"]), (-2, 2, &["xx", "xx", "xx", "xx"]), (12, 2, &["xx", "xx", "xx", "xx"])], front: &[]),
        // Sharp purple hair with a high bun, glowing violet eyes.
        Reyna => kit!("Feeds on every soul she sets eyes on", 0xb44ce0, (Calm, Rise, &[".a.", "awa", "aaa", ".a."], 0xd466ff),
            &[('s', 0xc08466), ('h', 0x3a1f52), ('H', 0x7a3fae), ('x', 0xc75cff), ('j', 0x2e1c42), ('J', 0x1c1030), ('a', 0x6a3a92), ('d', 0x1c1030), ('c', 0x3a1f52)],
            Glow(0xe070ff), Nose::Dot(0x7a2f5c), false,
            face: [&["...hhhhhh..."], &["..hHhhhhhh.."], &[".hHhhhhhhhh."], &["hHsssssshhhh"], &["hssssssssshh"], &["hsssssssssHh"], &["sssssssssshh"], &[".ssssssssshh"]],
            body: [&["aJxjjxJa"], &["jJJxxJJj"]], behind: &[(3, -4, &["..HH..", ".hhhH.", ".hhhh.", "..xx.."]), (10, 4, &["hhh", "hhh", "hhh", ".hh", ".h."])], front: &[]),
        // Black hair with a high tail, jade and white robes, healing orb.
        Sage => kit!("Will heal you. Might sigh about it", 0x40d8b4, (Sway, Orbit, &[".aa.", "awaa", "aaaa", ".aa."], 0x5af0d0),
            &[('s', 0xf4c9ac), ('h', 0x17161d), ('H', 0x34313f), ('x', 0x3fd0ac), ('w', WHITE), ('j', 0xeef4f0), ('J', 0xb8ccc4), ('a', 0x3fae92), ('d', 0x1f5a4c), ('c', 0x17161d)],
            Usual, SMILE, true,
            face: [&["...hhhhhh..."], &[".hhhhhhhhhh."], &["hhhhhHHhhhhh"], &["hhhssssssHhh"], &["hhsssssssshh"], &["hssssssssssh"], &["hssssssssssh"], &["h.ssssssss.h"]],
            body: [&["wxjwwjxw"], &["jxxjjxxj"]], behind: &[(3, -3, &[".xxxx.", ".hhhh.", "hhhhhh"]), (8, -2, &["..hhh.", ".hhhhh", "....hh", "....hh", "....hh", "....hh", "....hh", "....hh", "....h.", "....h."])], front: &[]),
        // Auburn ponytail, headband, green field gear and a hawk.
        Skye => kit!("Friend to every creature that bites", 0x7ccf4a, (Salute, Orbit, &["a...a", "aa.aa", ".awa.", "..a.."], 0x8ee05a),
            &[('s', 0xe0a884), ('h', 0x9c3e22), ('H', 0xc4592e), ('x', 0x6fbf3c), ('j', 0x3f6a48), ('J', 0x2a4832), ('a', 0xe0a884), ('d', 0x4a3424), ('c', 0x9c3e22)],
            Iris(0x6fbf3c), SMILE, true,
            face: [&["..hhhhhhh..."], &[".hHHhhhhhhh."], &["xxxxxxxxxxxx"], &["hsssssssshhh"], &["hssssssssshh"], &["sssssssssssh"], &["sssssssssss."], &[".ssssssssss."]],
            body: [&["ajxjjxja"], &["jJjxxjJj"]], behind: &[(9, 0, &["..hh.", ".hHhh", "..hHh", "..hhh", "..hHh", "...hh", "...h."])], front: &[]),
        // Long blond hair, cape and hood, one mechanical eye, bow.
        Sova => kit!("One sharp eye, one very sharp arrow", 0x5ac0ee, (Peek, Flank, &[".a.", "aaa", ".w.", ".w.", "a.a"], 0x6fd0ff),
            &[('s', 0xf0c4a2), ('h', 0xecd08a), ('H', 0xc4a45c), ('x', 0x4fb8ee), ('y', 0x2a3a52), ('j', 0x3f6486), ('J', 0x2b465e), ('a', 0x2a3a52), ('d', 0x2a2a34), ('w', WHITE), ('c', 0xecd08a)],
            Odd(0x3a6a98, 0x5ae8ff), SMILE, false,
            face: [&["...hhhhhhh.."], &["..hhhhhhhhh."], &[".hhHhhhhhhhh"], &["hhhHssssshhh"], &["hhsssssssyyh"], &["hhssssssssyh"], &["hhsssssssshh"], &["hH.ssssss.Hh"]],
            body: [&["JjyxxyjJ"], &["JjjyyjjJ"]], behind: &[(-3, 6, &["jj..............jj", "jJj............jJj", "jJj............jJj", "jj..............jj", "j................j"]), (13, -1, &["..d", ".d.", "d..", "d..", "d..", "d..", ".d.", "..d"])], front: &[]),
        // Grey quiff in black hair, golden shades, moustache, sand blazer.
        Tejo => kit!("Veteran consultant. Missiles on call", 0xe0a93a, (Salute, Toss, &["..a", ".ww", "aw.", "a.."], 0xff7a2a),
            &[('s', 0xb87a52), ('h', 0x1d1a1a), ('H', 0xd2d2d8), ('x', 0xf2b532), ('j', 0xc9a562), ('J', 0x9a7a40), ('y', 0x6a4430), ('a', 0xc9a562), ('d', 0x3a2c22), ('k', 0x23181a), ('c', 0x1d1a1a)],
            Usual, SMILE, false,
            face: [&["..HHHHhhhh.."], &[".hHHHhhhhhh."], &["hhhhhhhhhhhh"], &["hssssssssssh"], &["ssssssssssss"], &["ssssssssssss"], &["sshhhhhhhhss"], &[".sshsssshss."]],
            body: [&["jJysyyJj"], &["jkkJJkkj"]], behind: &[(4, -1, &["HHHH"])], front: &[(1, 3, &["xxxx..xxxx", "xkkxxxxkkx", "xkkx..xkkx", ".xx....xx."])]),
        // Cornrows, beard, one mutated blue arm and eye.
        Veto => kit!("Mutation beats every gadget", 0x3fc8e0, (Punch, Pulse, &["..a..", ".a.a.", "a.w.a", ".a.a.", "..a.."], 0x4fd8ff),
            &[('s', 0x7a4a32), ('h', 0x15121a), ('H', 0x3a3040), ('x', 0x35b8ee), ('y', 0xe8c268), ('j', 0x1f4a54), ('J', 0x143038), ('w', 0xe8dcc8), ('a', 0x7a4a32), ('d', 0x17171c), ('c', 0x15121a)],
            Odd(0xffd23c, 0x2a1822), SMILE, false,
            face: [&["..hHhHhHhH.."], &[".HhHhHhHhHh."], &["hHshHshHshHh"], &["xsssssssssss"], &["xxssssssssss"], &["xxssssssssss"], &["xhhsshhsshhh"], &[".hhhhhhhhhh."]],
            body: [&["jjwxxwjj"], &["jjyyyyjj"]], behind: &[(-3, 7, &["xxx", "xHx", "xxx", "x.x"])], front: &[(-1, 8, &["x", "x"])]),
        // Slick black bob, respirator, green-lit suit and toxic tubes.
        Viper => kit!("Do not breathe the green part", 0x4fe05a, (Calm, Fall, &[".aa.", "aaaa", "aawa", ".aa."], 0x6aee4a),
            &[('s', 0xecc0a4), ('h', 0x12151a), ('H', 0x2f4a38), ('x', 0x55e84a), ('j', 0x1f3a2c), ('J', 0x14261d), ('a', 0x14261d), ('d', 0x101814), ('k', 0x2a3430), ('c', 0x12151a)],
            Iris(0x55e84a), NONE, false,
            face: [&["...hhhhhhh.."], &[".hhHHHhhhhh."], &["hhhhhhhhhhhh"], &["hhsssssssshh"], &["hhsssssssshh"], &["hhsssssssshh"], &["hkkkxxxxkkkh"], &["hxkkkkkkkkxh"]],
            body: [&["JxjkkjxJ"], &["jjxjjxjj"]], behind: &[(-2, 6, &["x.", "x.", "xx", ".x"]), (12, 6, &[".x", ".x", "xx", "x."])], front: &[]),
        // Metal helmet with two horns, yellow eyes, white coat with roses.
        Vyse => kit!("Liquid metal with thorns in it", 0xc8b8e8, (Float, Fall, &[".a.", "awa", ".a.", ".h.", "hh."], 0xd06ab0),
            &[('S', 0x35323f), ('s', 0x4a4658), ('h', 0x9a94ae), ('H', 0xd8d4e8), ('x', 0xc45a9c), ('y', 0xffd23c), ('j', 0xeae8f2), ('J', 0xaaa4c0), ('a', 0x4a4658), ('d', 0x35323f), ('k', 0x25232c), ('c', 0x9a94ae)],
            Glow(0xffd83c), NONE, false,
            face: [&["...HHHHHH..."], &[".HHhhhhhhHH."], &["HhhhHHHHhhhH"], &["hssssHHssssh"], &["hsssssssssSh"], &["hssssssssssh"], &["HhhkkkkkkhhH"], &[".HhhkkkkhhH."]],
            body: [&["xjakkajx"], &["jjaxxajj"]], behind: &[(-2, -1, &["H..", "HH.", ".HH", ".hH"]), (11, -1, &["..H", ".HH", "HH.", "Hh."])], front: &[]),
        // Dark bob with white tips, tear pendant, yellow and navy, light.
        Waylay => kit!("Gone in a flash, literally", 0xffd85a, (Dash, Pulse, &["a...a", ".a.a.", "..w..", ".a.a.", "a...a"], 0xffe87a),
            &[('s', 0xd9a47c), ('h', 0x1c2440), ('H', 0xf4f6ff), ('x', 0x58b8ff), ('y', 0xf2c838), ('j', 0x26345c), ('J', 0x182240), ('a', 0xd9a47c), ('d', 0xf2c838), ('c', 0x1c2440)],
            Iris(0xe8b83c), SMILE, true,
            face: [&["...hhhhhhh.."], &[".hhhhhhhhhh."], &["hhhhhhhhhhhh"], &["hhhssssshhhh"], &["hhsssssssshh"], &["hhsssssssshh"], &["HHssssssssHH"], &["H.ssssssss.H"]],
            body: [&["ayjxxjya"], &["yyjjjjyy"]], behind: &[(5, -2, &[".hH.", "hhhH"])], front: &[]),
        // Spiky electric-blue hair, long jacket, a dimensional rift.
        Yoru => kit!("Came through a rift looking unimpressed", 0x3f7aff, (Flourish, Pulse, &[".aa", "a..", "a.w", "a..", ".aa"], 0x4a8cff),
            &[('s', 0xeebc9c), ('h', 0x2f6fe8), ('H', 0x6fb0ff), ('x', 0x58d8ff), ('j', 0x1f2c54), ('J', 0x141c38), ('y', 0xf0f4ff), ('a', 0x1f2c54), ('d', 0x141c38), ('c', 0x2f6fe8)],
            Iris(0x4a8cff), SMILE, false,
            face: [&["h.HhHHhhHh.h"], &["hhhhhHhhhhhh"], &["hhhhhhhhhhhh"], &["hhhsshssshhh"], &["hssssssssssh"], &["ssssssssssss"], &["ssssssssssss"], &[".ssssssssss."]],
            body: [&["jxJyyJxj"], &["jjJyyJjj"]], behind: &[(-1, -4, &["...H....H.....", ".H.HH..HH..H..", ".HhHhHHhHhHH..", "hHhhhhhhhhhHh.", "hhhhhhhhhhhhhH", "h............h"])], front: &[]),
    }
}

pub(super) fn look(agent: Agent) -> Look {
    kit(agent).look
}

pub(super) fn about(agent: Agent) -> &'static str {
    kit(agent).about
}

pub(super) fn tint(agent: Agent) -> Ink {
    kit(agent).tint
}

/// The idle show of one agent: how long, how it holds itself, and what flies.
pub(super) fn signature(agent: Agent) -> Vec<(u32, Pose, Vec<Air>)> {
    let (moves, path, part, ink) = kit(agent).moves;
    let calm = Pose { eye: Eye::Open, ..HAPPY };
    let mut steps = vec![];
    for i in 0..8i32 {
        let odd = i % 2;
        let side = [0, 1, 1, 1, 0, -1, -1, -1][i as usize];
        let pose = match moves {
            Move::Float => Pose { up: [0, 1, 2, 3, 3, 2, 1, 0][i as usize], left: Paw::Out, right: Paw::Out, eye: Eye::Shiny, ..calm },
            Move::Punch => Pose { lean: side, dx: side, left: if odd == 0 { Paw::Out } else { Paw::Up }, right: if odd == 0 { Paw::Up } else { Paw::Out }, mouth: Mouth::Open, ..calm },
            Move::Salute => Pose { right: if i < 5 { Paw::Cheek } else { Paw::Up }, tall: (i == 5) as i32, ..calm },
            Move::Flourish => Pose { right: [Paw::Down, Paw::Cheek, Paw::Up, Paw::Wave, Paw::Wave, Paw::Out, Paw::Out, Paw::Down][i as usize], lean: -side, eye: if i > 4 { Eye::Happy } else { Eye::Open }, ..calm },
            Move::Peek => Pose { look: side, dx: side, tall: -((i > 2) as i32), eye: if i == 3 { Eye::Half } else { Eye::Open }, ..calm },
            Move::Prowl => Pose { dx: side * 2, lean: side, tall: -1, look: side, eye: Eye::Half, mouth: Mouth::Small, ..calm },
            Move::Sway => Pose { dx: side, lean: -side, left: if side < 0 { Paw::Wave } else { Paw::Down }, right: if side > 0 { Paw::Wave } else { Paw::Down }, eye: Eye::Happy, ..calm },
            Move::Calm => Pose { tall: (i > 2 && i < 6) as i32, eye: if i > 2 && i < 6 { Eye::Shut } else { Eye::Open }, right: if i > 1 && i < 6 { Paw::Out } else { Paw::Down }, ..calm },
            Move::Dash => Pose { at: [0, -1, -3, -1, 1, 3, 1, 0][i as usize], turned: [0, -1, -1, 0, 1, 1, 0, 0][i as usize], lean: side, foot: side, ..calm },
            Move::Bop => Pose { tall: -odd, foot: odd * 2 - 1, dy: odd, eye: Eye::Happy, mouth: Mouth::Open, left: if odd == 0 { Paw::Up } else { Paw::Down }, ..calm },
            Move::Stomp => Pose { up: [0, 2, 0, 0, 0, 2, 0, 0][i as usize], tall: if i == 2 || i == 6 { -1 } else { 0 }, left: Paw::Out, right: Paw::Out, ..calm },
        };
        let (x, y) = match path {
            Path::Orbit => [(0, 6), (1, 2), (5, 0), (11, 0), (15, 2), (16, 7), (14, 11), (1, 11)][i as usize],
            Path::Rise => (if odd == 0 { 0 } else { 16 }, 13 - i * 2 + odd * 3),
            Path::Toss => ((i * 3).min(16), [9, 5, 2, 0, 0, 2, 5, 9][i as usize]),
            Path::Pulse => (if i < 4 { 0 } else { 15 }, 8 - (i % 4)),
            Path::Scurry => ([0, 1, 2, 1, 0, 1, 2, 1][i as usize], 12 - odd * 2),
            Path::Fall => (if i % 4 < 2 { 0 } else { 16 }, i * 2 - 1),
            Path::Flank => (if odd == 0 { -1 + i / 3 } else { 17 - i / 3 }, 8 + odd),
        };
        steps.push((if i == 3 { 20 } else { 11 }, pose, vec![Air::Prop(x, y, part, ink)]));
    }
    steps.push((30, Pose { eye: Eye::Shiny, mouth: Mouth::Smile, ..calm }, vec![]));
    steps.push((8, Pose { eye: Eye::Shut, ..calm }, vec![]));
    steps.push((36, calm, vec![]));
    steps
}

/// The eyes of an agent that does not have ordinary ones. False leaves them to
/// the usual drawing.
pub(super) fn eyes(g: &mut super::Grid, (x, y): (i32, i32), eyes: Eyes, pose: &Pose) -> bool {
    let shut = matches!(pose.eye, Eye::Shut | Eye::Happy | Eye::Tight);
    let at = x + pose.look;
    match eyes {
        Eyes::Usual | Eyes::Iris(_) | Eyes::Odd(..) => return false,
        Eyes::Glow(ink) => {
            for left in [2, 8] {
                if shut {
                    g.dots(&[(x + left, y + 4), (x + left + 1, y + 4)], ink);
                } else {
                    g.dots(&[(at + left, y + 3), (at + left + 1, y + 3)], DARK);
                    g.dots(&[(at + left, y + 4), (at + left + 1, y + 4), (at + left, y + 5), (at + left + 1, y + 5)], ink);
                    g.dot((at + left, y + 4), WHITE);
                }
            }
        }
        Eyes::Slits(ink) => {
            // Three slits a side, one above the other, curving to the middle.
            for (from, way) in [(2, 1), (9, -1)] {
                for (row, lean) in [(2, 1), (4, 0), (6, 1)] {
                    if shut && row != 4 {
                        continue;
                    }
                    let start = x + from + lean * way + pose.look;
                    g.dots(&[(start, y + row), (start + way, y + row)], if row == 4 { 0xd8e8ff } else { ink });
                }
            }
        }
        Eyes::Visor(ink) => {
            let (from, to) = if shut { (4, 7) } else { (2, 9) };
            for i in from..=to {
                g.dot((at + i, y + 4), ink);
            }
            if !shut {
                g.dots(&[(at + 5, y + 4), (at + 6, y + 4)], WHITE);
            }
        }
        Eyes::Lenses(ink) => {
            g.dots(&[(at + 2, y + 4), (at + 3, y + 4)], if shut { 0x3a6a78 } else { ink });
            g.dots(&[(at + 7, y + 4), (at + 8, y + 4), (at + 9, y + 4)], ink);
            if !shut {
                g.dots(&[(at + 7, y + 3), (at + 8, y + 3), (at + 7, y + 5), (at + 8, y + 5)], ink);
                g.dot((at + 7, y + 3), WHITE);
            }
        }
    }
    true
}

/// How an agent says hello when it has just been picked: it holds up its own
/// thing and greets you in its own manner.
pub(super) fn greeting(agent: Agent, step: i32) -> (Pose, Vec<Air>) {
    let (moves, _, part, ink) = kit(agent).moves;
    let (i, odd) = (step as usize % 4, step % 2);
    let sway = [-1, 0, 1, 0][i];
    let wave = if odd == 0 { Paw::Wave } else { Paw::Up };
    let calm = Pose { mouth: Mouth::Smile, left: wave, right: Paw::Out, ..HAPPY };
    // How high it holds its thing, and how it stands.
    let (lift, pose) = match moves {
        Move::Float => ([3, 2, 1, 2][i], Pose { up: [1, 2, 3, 2][i], left: Paw::Out, eye: Eye::Shiny, ..calm }),
        Move::Punch => (odd * 3, Pose { left: if odd == 0 { Paw::Up } else { Paw::Out }, right: if odd == 0 { Paw::Out } else { Paw::Up }, mouth: Mouth::Open, lean: sway, ..calm }),
        Move::Salute => (1, Pose { left: Paw::Cheek, right: Paw::Up, eye: Eye::Open, tall: (i < 2) as i32, ..calm }),
        Move::Flourish => ([0, 2, 4, 2][i], Pose { right: Paw::Up, lean: -sway, eye: if i == 2 { Eye::Happy } else { Eye::Shiny }, ..calm }),
        Move::Peek => (1, Pose { dx: sway, look: sway, tall: -odd, eye: Eye::Open, ..calm }),
        Move::Prowl => ([1, 1, 2, 2][i], Pose { left: Paw::Down, dx: sway, lean: sway, tall: -1, eye: Eye::Half, mouth: Mouth::Small, ..calm }),
        Move::Sway => (odd, Pose { dx: sway, lean: -sway, ..calm }),
        Move::Calm => (1, Pose { left: if i < 2 { Paw::Wave } else { Paw::Down }, eye: if i == 3 { Eye::Shut } else { Eye::Open }, ..calm }),
        Move::Dash => (odd * 2, Pose { dx: sway * 2, lean: sway, foot: sway, mouth: Mouth::Open, ..calm }),
        Move::Bop => (odd * 2, Pose { tall: -odd, foot: odd * 2 - 1, dy: odd, mouth: Mouth::Open, ..calm }),
        Move::Stomp => ([0, 3, 0, 0][i], Pose { up: [0, 2, 0, 0][i], tall: -((i == 2) as i32), left: Paw::Up, ..calm }),
    };
    // Held high, and on the other side of a ponytail or a bow.
    let x = if matches!(agent, Agent::Sage | Agent::Sova) { 0 } else { 20 - part[0].len() as i32 };
    (pose, vec![Air::Prop(x, (4 - lift).max(0), part, ink)])
}
