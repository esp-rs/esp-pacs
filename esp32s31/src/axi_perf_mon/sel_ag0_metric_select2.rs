#[doc = "Register `SEL_AG0_METRIC_SELECT2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG0_METRIC_SELECT2` writer"]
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
    #[doc = "Bits 0:31 - Metric select Reg for sel agent, each agent use 8 bits, low 5 bits means which metric is selected for current counter, high 3 bits means range metric this counter measured, a counter can use metric and range measure at the same time"]
    #[inline(always)]
    pub fn sel_ag0_metric_select2(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Metric select Reg for sel agent, each agent use 8 bits, low 5 bits means which metric is selected for current counter, high 3 bits means range metric this counter measured, a counter can use metric and range measure at the same time"]
    #[inline(always)]
    pub fn sel_ag0_metric_select2(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG0_METRIC_SELECT2_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SEL_AG0_METRIC_SELECT2_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SEL_AG0_METRIC_SELECT2` register"]
pub struct SEL_AG0_METRIC_SELECT2_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG0_METRIC_SELECT2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
