#[doc = "Register `TXFIFO_START_ADDR` reader"]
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
    #[doc = "Bits 0:31 - Represents the I2C TX FIFO first address."]
    #[inline(always)]
    pub fn txfifo_start_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`TXFIFO_START_ADDR` register"]
pub struct TXFIFO_START_ADDR_SPEC;
unsafe impl crate::RegisterSpec for TXFIFO_START_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
