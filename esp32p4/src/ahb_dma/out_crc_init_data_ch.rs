#[doc = "Register `OUT_CRC_INIT_DATA_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_CRC_INIT_DATA_CH%s` writer"]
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
    #[doc = "Bits 0:31 - This register is used to config ch0 of tx crc initial value"]
    #[inline(always)]
    pub fn out_crc_init_data_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - This register is used to config ch0 of tx crc initial value"]
    #[inline(always)]
    pub fn out_crc_init_data_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_CRC_INIT_DATA_CH_SPEC, 32, u32> {
        <crate::FieldWriter<'_, OUT_CRC_INIT_DATA_CH_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`OUT_CRC_INIT_DATA_CH%s` register"]
pub struct OUT_CRC_INIT_DATA_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_CRC_INIT_DATA_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
