#[doc = "Register `STATUS0` reader"]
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
    #[doc = "Bits 0:21 - NA"]
    #[inline(always)]
    pub fn ch1_cmpltd_blk_tfr_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
#[doc = "`STATUS0` register"]
pub struct STATUS0_SPEC;
unsafe impl crate::RegisterSpec for STATUS0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
