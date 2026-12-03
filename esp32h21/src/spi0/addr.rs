#[doc = "Register `ADDR` reader"]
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
    #[doc = "Bits 0:31 - In SPI0 USR_CMD mode when SPI_MEM_USR is set, it is the memory address."]
    #[inline(always)]
    pub fn usr_addr_value(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`ADDR` register"]
pub struct ADDR_SPEC;
unsafe impl crate::RegisterSpec for ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
