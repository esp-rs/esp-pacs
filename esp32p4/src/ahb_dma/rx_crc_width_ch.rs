#[doc = "Register `RX_CRC_WIDTH_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CRC_WIDTH_CH%s` writer"]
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
    #[doc = "Bits 0:1 - reserved"]
    #[inline(always)]
    pub fn rx_crc_width_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - reserved"]
    #[inline(always)]
    pub fn rx_crc_lautch_flga_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - reserved"]
    #[inline(always)]
    pub fn rx_crc_width_ch(&mut self) -> crate::FieldWriter<'_, RX_CRC_WIDTH_CH_SPEC, 2> {
        <crate::FieldWriter<'_, RX_CRC_WIDTH_CH_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - reserved"]
    #[inline(always)]
    pub fn rx_crc_lautch_flga_ch(&mut self) -> crate::BitWriter<'_, RX_CRC_WIDTH_CH_SPEC> {
        <crate::BitWriter<'_, RX_CRC_WIDTH_CH_SPEC>>::new(self, 2)
    }
}
#[doc = "`RX_CRC_WIDTH_CH%s` register"]
pub struct RX_CRC_WIDTH_CH_SPEC;
unsafe impl crate::RegisterSpec for RX_CRC_WIDTH_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
