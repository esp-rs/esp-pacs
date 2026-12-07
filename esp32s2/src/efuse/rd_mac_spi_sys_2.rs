#[doc = "Register `RD_MAC_SPI_SYS_2` reader"]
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
    #[doc = "Bits 0:31 - Stores the first part of SPI_PAD_CONF."]
    #[inline(always)]
    pub fn spi_pad_conf_1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_MAC_SPI_SYS_2` register"]
pub struct RD_MAC_SPI_SYS_2_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SPI_SYS_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
