#[doc = "Register `VDD_SPI_STATUS` reader"]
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
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn stable_vdd_spi_pwr_drv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`VDD_SPI_STATUS` register"]
pub struct VDD_SPI_STATUS_SPEC;
unsafe impl crate::RegisterSpec for VDD_SPI_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
