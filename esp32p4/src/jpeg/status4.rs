#[doc = "Register `STATUS4` reader"]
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
    #[doc = "Bits 0:31 - the hufman bitstream during encoding process"]
    #[inline(always)]
    pub fn hfm_bitstream(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`STATUS4` register"]
pub struct STATUS4_SPEC;
unsafe impl crate::RegisterSpec for STATUS4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
