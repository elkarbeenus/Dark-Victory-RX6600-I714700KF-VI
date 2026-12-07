//! The console's GFX10 code made runnable on a PC RDNA2 card (gfx1030-1036)
//! as it is (the 6600xt line, docs/NATIVE-ISA.md).
//!
//! 98.9 % of the title's instructions are gfx10.3 code bit for bit. The rest
//! are GFX10.1 instructions gfx10.3 dropped; each has a gfx10.3 instruction
//! of the same length, so no branch or code-relative table moves:
//!
//! ```text
//! v_mac_f32   (VOP2 0x01f, VOP3 0x11f) -> v_fmac_f32  (VOP2 0x02b, VOP3 0x12b)
//! v_madmk_f32 (VOP2 0x020)             -> v_fmamk_f32 (VOP2 0x02c)
//! v_madak_f32 (VOP2 0x021)             -> v_fmaak_f32 (VOP2 0x02d)
//! v_mad_f32   (VOP3 0x141)             -> v_fma_f32   (VOP3 0x14b)
//! v_nop in VOP3 (0x180) with operands  -> v_nop (VOP1) for each of its dwords
//! ```
//!
//! The f32 ones become fused (one rounding instead of two): within half an
//! ulp of the console's result. `v_mad_legacy_f32`/`v_mac_legacy_f32` keep
//! their encoding: gfx10.3 runs those opcodes as `v_fma_legacy_f32`/
//! `v_fmac_legacy_f32`, which the console's RDNA 2 does as well (the
//! translator's `legacy_fmad`).

use crate::ShaderError;
use crate::gfx10::{self, Encoding};

/// What [`patch`] changed, by kind.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Patched {
    pub mac: u32,
    pub madmk: u32,
    pub madak: u32,
    pub mad: u32,
    pub nop: u32,
}

impl Patched {
    pub fn total(&self) -> u32 {
        self.mac + self.madmk + self.madak + self.mad + self.nop
    }
}

/// gfx10.3's VOP1 `v_nop`.
const V_NOP: u32 = 0x7E00_0000;

fn vop2_op(w: u32) -> u32 {
    w >> 25 & 0x3F
}

fn with_vop2_op(w: u32, op: u32) -> u32 {
    w & !(0x3F << 25) | op << 25
}

fn vop3_op(w: u32) -> u32 {
    w >> 16 & 0x3FF
}

fn with_vop3_op(w: u32, op: u32) -> u32 {
    w & !(0x3FF << 16) | op << 16
}

/// The code with every GFX10.1-only instruction replaced by its gfx10.3
/// equal (see the module). Instructions are found as the decoder finds them
/// (control flow from offset 0); data after the program stays as it is.
pub fn patch(code: &[u8]) -> Result<(Vec<u8>, Patched), ShaderError> {
    let mut out = code.to_vec();
    let mut done = Patched::default();
    for i in gfx10::decode(code)? {
        let at = i.offset;
        let w0 = i.words[0];
        let put = |out: &mut Vec<u8>, k: usize, w: u32| {
            out[at + 4 * k..at + 4 * k + 4].copy_from_slice(&w.to_le_bytes());
        };
        match i.encoding {
            Encoding::Vop2 => {
                let to = match vop2_op(w0) {
                    0x1F => {
                        done.mac += 1;
                        0x2B
                    }
                    0x20 => {
                        done.madmk += 1;
                        0x2C
                    }
                    0x21 => {
                        done.madak += 1;
                        0x2D
                    }
                    _ => continue,
                };
                put(&mut out, 0, with_vop2_op(w0, to));
            }
            Encoding::Vop3 => match vop3_op(w0) {
                0x11F => {
                    done.mac += 1;
                    put(&mut out, 0, with_vop3_op(w0, 0x12B));
                }
                0x141 => {
                    done.mad += 1;
                    put(&mut out, 0, with_vop3_op(w0, 0x14B));
                }
                0x180 => {
                    done.nop += 1;
                    for k in 0..i.words.len() {
                        put(&mut out, k, V_NOP);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    Ok((out, done))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    /// `s_endpgm`, so the decoder stops.
    const END: u32 = 0xBF81_0000;

    // Expected words: what LLVM 22's assembler encodes for gfx1032
    // (clang -cc1as -target-cpu gfx1032 -show-encoding).

    #[test]
    fn mac_becomes_fmac() {
        // v_mac_f32 v1, v2, v3 (GFX10.1: opcode 0x1f) -> v_fmac_f32_e32 v1, v2, v3
        let code = bytes(&[0x3E02_0702, END]);
        let (out, n) = patch(&code).unwrap();
        assert_eq!(out, bytes(&[0x5602_0702, END]));
        assert_eq!(n.mac, 1);
    }

    #[test]
    fn madak_becomes_fmaak_with_its_literal() {
        // v_madak_f32 v1, v2, v3, 1.0 -> v_fmaak_f32 v1, v2, v3, 0x3f800000
        let code = bytes(&[0x4202_0702, 0x3F80_0000, END]);
        let (out, n) = patch(&code).unwrap();
        assert_eq!(out, bytes(&[0x5A02_0702, 0x3F80_0000, END]));
        assert_eq!(n.madak, 1);
    }

    #[test]
    fn mad_becomes_fma() {
        // v_mad_f32 v1, v2, v3, v4 -> v_fma_f32 v1, v2, v3, v4 (d54b0001 04120702)
        let code = bytes(&[0xD541_0001, 0x0412_0702, END]);
        let (out, n) = patch(&code).unwrap();
        assert_eq!(out, bytes(&[0xD54B_0001, 0x0412_0702, END]));
        assert_eq!(n.mad, 1);
    }

    #[test]
    fn vop3_nop_with_a_literal_becomes_three_nops() {
        let code = bytes(&[0xD580_83E7, 0x03FF_BFB9, 0x1086_6E4D, END]);
        let (out, n) = patch(&code).unwrap();
        assert_eq!(out, bytes(&[V_NOP, V_NOP, V_NOP, END]));
        assert_eq!(n.nop, 1);
    }

    #[test]
    fn gfx103_code_and_trailing_data_stay() {
        // v_fmac_f32 (already gfx10.3), s_endpgm, then data that would read as v_mac_f32.
        let code = bytes(&[0x5602_0702, END, 0x3E02_0702]);
        let (out, n) = patch(&code).unwrap();
        assert_eq!(out, code);
        assert_eq!(n.total(), 0);
    }
}
