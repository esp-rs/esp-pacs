#[doc = "Register `OUT_ETM_CONF_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_ETM_CONF_CH%s` writer"]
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
    #[doc = "Bit 0 - Configures the enable of the etm function, 1 is enable."]
    #[inline(always)]
    pub fn out_etm_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the enable of the descriptors loop etm function, 1 is enable."]
    #[inline(always)]
    pub fn out_etm_loop_en_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Configures the maximum number of cacheable descriptors."]
    #[inline(always)]
    pub fn out_dscr_task_mak_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the enable of the etm function, 1 is enable."]
    #[inline(always)]
    pub fn out_etm_en_ch(&mut self) -> crate::BitWriter<'_, OUT_ETM_CONF_CH_SPEC> {
        <crate::BitWriter<'_, OUT_ETM_CONF_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the enable of the descriptors loop etm function, 1 is enable."]
    #[inline(always)]
    pub fn out_etm_loop_en_ch(&mut self) -> crate::BitWriter<'_, OUT_ETM_CONF_CH_SPEC> {
        <crate::BitWriter<'_, OUT_ETM_CONF_CH_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - Configures the maximum number of cacheable descriptors."]
    #[inline(always)]
    pub fn out_dscr_task_mak_ch(&mut self) -> crate::FieldWriter<'_, OUT_ETM_CONF_CH_SPEC, 2> {
        <crate::FieldWriter<'_, OUT_ETM_CONF_CH_SPEC, 2>>::new(self, 2)
    }
}
#[doc = "`OUT_ETM_CONF_CH%s` register"]
pub struct OUT_ETM_CONF_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_ETM_CONF_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
