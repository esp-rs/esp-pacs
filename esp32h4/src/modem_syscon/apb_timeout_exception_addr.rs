#[doc = "Register `APB_TIMEOUT_EXCEPTION_ADDR` reader"]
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
    pub fn modem_apb_timeout_exception_paddr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`APB_TIMEOUT_EXCEPTION_ADDR` register"]
pub struct APB_TIMEOUT_EXCEPTION_ADDR_SPEC;
unsafe impl crate::RegisterSpec for APB_TIMEOUT_EXCEPTION_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
