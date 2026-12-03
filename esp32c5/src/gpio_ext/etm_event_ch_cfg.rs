#[doc = "Register `ETM_EVENT_CH%s_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ETM_EVENT_CH%s_CFG` writer"]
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
    #[doc = "Bits 0:5 - Configures to select GPIO for ETM event channel.\\\\ 0: Select GPIO0\\\\ 1: Select GPIO1\\\\ ......\\\\ 27: Select GPIO27\\\\ 28: Select GPIO28\\\\ 29 ~ 63: Reserved\\\\"]
    #[inline(always)]
    pub fn etm_ch0_event_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 7 - Configures whether or not to enable ETM event send.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn etm_ch0_event_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures to select GPIO for ETM event channel.\\\\ 0: Select GPIO0\\\\ 1: Select GPIO1\\\\ ......\\\\ 27: Select GPIO27\\\\ 28: Select GPIO28\\\\ 29 ~ 63: Reserved\\\\"]
    #[inline(always)]
    pub fn etm_ch0_event_sel(&mut self) -> crate::FieldWriter<'_, ETM_EVENT_CH_CFG_SPEC, 6> {
        <crate::FieldWriter<'_, ETM_EVENT_CH_CFG_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 7 - Configures whether or not to enable ETM event send.\\\\ 0: Not enable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn etm_ch0_event_en(&mut self) -> crate::BitWriter<'_, ETM_EVENT_CH_CFG_SPEC> {
        <crate::BitWriter<'_, ETM_EVENT_CH_CFG_SPEC>>::new(self, 7)
    }
}
#[doc = "`ETM_EVENT_CH%s_CFG` register"]
pub struct ETM_EVENT_CH_CFG_SPEC;
unsafe impl crate::RegisterSpec for ETM_EVENT_CH_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
