#[doc = "Register `EXTMEM_REJECT_ADDR` reader"]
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
    #[doc = "Bits 0:31 - This register store the first address rejected by permission control when accessing external RAM."]
    #[inline(always)]
    pub fn extmem_reject_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`EXTMEM_REJECT_ADDR` register"]
pub struct EXTMEM_REJECT_ADDR_SPEC;
unsafe impl crate::RegisterSpec for EXTMEM_REJECT_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
