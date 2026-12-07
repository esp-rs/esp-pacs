#[doc = "Register `HP_CLK_CTRL` reader"]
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
    #[doc = "Bits 0:6 - XTAL Clock Freq Indication. 7'd40: xtal_40m, 7'd48: xtal_48m"]
    #[inline(always)]
    pub fn clk_xtal_freq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "`HP_CLK_CTRL` register"]
pub struct HP_CLK_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_CLK_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x28;
}
