#[doc = "Register `OUT_CRC_CLEAR_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_CRC_CLEAR_CH%s` writer"]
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
    #[doc = "Bit 0 - This register is used to clear ch0 of tx crc result"]
    #[inline(always)]
    pub fn out_crc_clear_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This register is used to clear ch0 of tx crc result"]
    #[inline(always)]
    pub fn out_crc_clear_ch(&mut self) -> crate::BitWriter<'_, OUT_CRC_CLEAR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_CRC_CLEAR_CH_SPEC>>::new(self, 0)
    }
}
#[doc = "`OUT_CRC_CLEAR_CH%s` register"]
pub struct OUT_CRC_CLEAR_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_CRC_CLEAR_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
