#[doc = "Register `TX_CRC_DATA_EN_WR_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CRC_DATA_EN_WR_DATA` writer"]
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
    #[doc = "Bits 0:15 - reserved"]
    #[inline(always)]
    pub fn tx_crc_data_en_wr_data(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - reserved"]
    #[inline(always)]
    pub fn tx_crc_data_en_wr_data(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_CRC_DATA_EN_WR_DATA_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TX_CRC_DATA_EN_WR_DATA_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`TX_CRC_DATA_EN_WR_DATA` register"]
pub struct TX_CRC_DATA_EN_WR_DATA_SPEC;
unsafe impl crate::RegisterSpec for TX_CRC_DATA_EN_WR_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
