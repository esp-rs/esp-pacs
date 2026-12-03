#[doc = "Register `_0_TO_EOF_BFR_DES_ADDR` reader"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn slc0_to_eof_bfr_des_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`_0_TO_EOF_BFR_DES_ADDR` register"]
pub struct _0_TO_EOF_BFR_DES_ADDR_SPEC;
unsafe impl crate::RegisterSpec for _0_TO_EOF_BFR_DES_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
