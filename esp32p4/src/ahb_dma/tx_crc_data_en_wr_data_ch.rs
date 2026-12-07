#[doc = "Register `TX_CRC_DATA_EN_WR_DATA_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CRC_DATA_EN_WR_DATA_CH%s` writer"]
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
    #[doc = "Bits 0:7 - reserved"]
    #[inline(always)]
    pub fn tx_crc_data_en_wr_data_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - reserved"]
    #[inline(always)]
    pub fn tx_crc_data_en_wr_data_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_CRC_DATA_EN_WR_DATA_CH_SPEC, 8> {
        <crate::FieldWriter<'_, TX_CRC_DATA_EN_WR_DATA_CH_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`TX_CRC_DATA_EN_WR_DATA_CH%s` register"]
pub struct TX_CRC_DATA_EN_WR_DATA_CH_SPEC;
unsafe impl crate::RegisterSpec for TX_CRC_DATA_EN_WR_DATA_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
