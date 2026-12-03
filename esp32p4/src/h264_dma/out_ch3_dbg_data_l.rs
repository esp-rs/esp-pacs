#[doc = "Register `OUT_CH3_DBG_DATA_L` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_CH3_DBG_DATA_L` writer"]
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
    #[doc = "Bits 0:31 - configures out channel 3 debug data bit 31-0"]
    #[inline(always)]
    pub fn h264_out_ch3_dbg_data_l(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - configures out channel 3 debug data bit 31-0"]
    #[inline(always)]
    pub fn h264_out_ch3_dbg_data_l(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_CH3_DBG_DATA_L_SPEC, 32, u32> {
        <crate::FieldWriter<'_, OUT_CH3_DBG_DATA_L_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`OUT_CH3_DBG_DATA_L` register"]
pub struct OUT_CH3_DBG_DATA_L_SPEC;
unsafe impl crate::RegisterSpec for OUT_CH3_DBG_DATA_L_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
