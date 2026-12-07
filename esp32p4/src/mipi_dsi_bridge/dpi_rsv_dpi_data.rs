#[doc = "Register `DPI_RSV_DPI_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPI_RSV_DPI_DATA` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:29 - this field controls the pixel data sent to dsi_host when dsi_bridge fifo underflow"]
    #[inline(always)]
    pub fn dpi_rsv_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x3fff_ffff)
    }
    #[doc = "Bit 30 - Configures data debug feature enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpi_dbg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:29 - this field controls the pixel data sent to dsi_host when dsi_bridge fifo underflow"]
    #[inline(always)]
    pub fn dpi_rsv_data(&mut self) -> crate::FieldWriter<'_, DPI_RSV_DPI_DATA_SPEC, 30, u32> {
        <crate::FieldWriter<'_, DPI_RSV_DPI_DATA_SPEC, 30, u32>>::new(self, 0)
    }
    #[doc = "Bit 30 - Configures data debug feature enable. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn dpi_dbg_en(&mut self) -> crate::BitWriter<'_, DPI_RSV_DPI_DATA_SPEC> {
        <crate::BitWriter<'_, DPI_RSV_DPI_DATA_SPEC>>::new(self, 30)
    }
}
#[doc = "`DPI_RSV_DPI_DATA` register"]
pub struct DPI_RSV_DPI_DATA_SPEC;
unsafe impl crate::RegisterSpec for DPI_RSV_DPI_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3fff;
}
