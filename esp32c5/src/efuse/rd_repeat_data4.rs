#[doc = "Register `RD_REPEAT_DATA4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:8 - Set the bits to control validation of HUK generate mode.\\\\ Odd of 1 is invalid.\\\\ Even of 1 is valid.\\\\"]
    #[inline(always)]
    pub fn huk_gen_state(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:11 - Represents whether XTAL frequency is 48MHz or not. If not, 40MHz XTAL will be used. If this field contains Odd number bit '1': Enable 48MHz XTAL\\\\ Even number bit '1': Enable 40MHz XTAL."]
    #[inline(always)]
    pub fn xtal_48m_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bit 12 - Specify the XTAL frequency selection is decided by eFuse or strapping-PAD-state. 1: eFuse\\\\ 0: strapping-PAD-state."]
    #[inline(always)]
    pub fn xtal_48m_sel_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents whether to disable P192 curve in ECDSA.\\\\ 1: Disabled.\\\\ 0: Not disable."]
    #[inline(always)]
    pub fn ecdsa_disable_p192(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents whether to force ecc to use const-time calculation mode. \\\\ 1: Enable. \\\\ 0: Disable."]
    #[inline(always)]
    pub fn ecc_force_const_time(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
}
#[doc = "`RD_REPEAT_DATA4` register"]
pub struct RD_REPEAT_DATA4_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
