#[doc = "Register `FILTER_CONTROL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_CONTROL` writer"]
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
    #[doc = "Bit 0 - Configure whether to enable filtering. \\\\0: Disable, always match.\\\\ 1: Enable"]
    #[inline(always)]
    pub fn filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configure whether to enable the comparator match mode. \\\\0: Disable \\\\1: Enable, the comparator must be high in order for the filter to match"]
    #[inline(always)]
    pub fn match_comp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configure whether to enable the privilege match mode. \\\\0: Disable \\\\1: Enable, match privilege levels specified by \\hyperref\\[fielddesc:TRACEMATCHCHOICEPRIVILEGE\\]{TRACE_MATCH_CHOICE_PRIVILEGE}."]
    #[inline(always)]
    pub fn match_privilege(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configure whether to enable ecause match mode. \\\\0: Disable \\\\1: Enable, start matching from exception cause codes specified by \\hyperref\\[fielddesc:TRACEMATCHCHOICEECAUSE\\]{TRACE_MATCH_CHOICE_ECAUSE}, and stop matching upon return from the 1st matching exception."]
    #[inline(always)]
    pub fn match_ecause(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configure whether to enable the interrupt match mode. \\\\0: Disable \\\\1: Enable, start matching from a trap with the interrupt level codes specified by \\hyperref\\[fielddesc:TRACEMATCHVALUEINTERRUPT\\]{TRACE_MATCH_VALUE_INTERRUPT}, and stop matching upon return from the 1st matching trap."]
    #[inline(always)]
    pub fn match_interrupt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configure whether to enable filtering. \\\\0: Disable, always match.\\\\ 1: Enable"]
    #[inline(always)]
    pub fn filter_en(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configure whether to enable the comparator match mode. \\\\0: Disable \\\\1: Enable, the comparator must be high in order for the filter to match"]
    #[inline(always)]
    pub fn match_comp(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configure whether to enable the privilege match mode. \\\\0: Disable \\\\1: Enable, match privilege levels specified by \\hyperref\\[fielddesc:TRACEMATCHCHOICEPRIVILEGE\\]{TRACE_MATCH_CHOICE_PRIVILEGE}."]
    #[inline(always)]
    pub fn match_privilege(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configure whether to enable ecause match mode. \\\\0: Disable \\\\1: Enable, start matching from exception cause codes specified by \\hyperref\\[fielddesc:TRACEMATCHCHOICEECAUSE\\]{TRACE_MATCH_CHOICE_ECAUSE}, and stop matching upon return from the 1st matching exception."]
    #[inline(always)]
    pub fn match_ecause(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configure whether to enable the interrupt match mode. \\\\0: Disable \\\\1: Enable, start matching from a trap with the interrupt level codes specified by \\hyperref\\[fielddesc:TRACEMATCHVALUEINTERRUPT\\]{TRACE_MATCH_VALUE_INTERRUPT}, and stop matching upon return from the 1st matching trap."]
    #[inline(always)]
    pub fn match_interrupt(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 4)
    }
}
#[doc = "`FILTER_CONTROL` register"]
pub struct FILTER_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for FILTER_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
