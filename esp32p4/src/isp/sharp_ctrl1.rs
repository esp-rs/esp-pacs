#[doc = "Register `SHARP_CTRL1` reader"]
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
    #[doc = "Bits 0:7 - this field configures sharp max gradient, refresh at the end of each frame end"]
    #[inline(always)]
    pub fn sharp_gradient_max(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`SHARP_CTRL1` register"]
pub struct SHARP_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for SHARP_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
