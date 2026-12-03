#[doc = "Register `FILTER_MATCH_CONTROL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_MATCH_CONTROL` writer"]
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
    #[doc = "Bit 0 - Configures the privilege level for matching. Valid only when \\hyperref\\[fielddesc:TRACEMATCHPRIVILEGE\\]{TRACE_MATCH_PRIVILEGE} is set. \\\\0: User mode. \\\\1: Machine mode"]
    #[inline(always)]
    pub fn match_choice_privilege(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the interrupt level for match. Valid only when when \\hyperref\\[fielddesc:TRACEMATCHINTERRUPT\\]{TRACE_MATCH_INTERRUP} is set. \\\\0: itype=2. \\\\0: itype=2."]
    #[inline(always)]
    pub fn match_value_interrupt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:7 - Configures the ecause code for matching."]
    #[inline(always)]
    pub fn match_choice_ecause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the privilege level for matching. Valid only when \\hyperref\\[fielddesc:TRACEMATCHPRIVILEGE\\]{TRACE_MATCH_PRIVILEGE} is set. \\\\0: User mode. \\\\1: Machine mode"]
    #[inline(always)]
    pub fn match_choice_privilege(&mut self) -> crate::BitWriter<'_, FILTER_MATCH_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_MATCH_CONTROL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the interrupt level for match. Valid only when when \\hyperref\\[fielddesc:TRACEMATCHINTERRUPT\\]{TRACE_MATCH_INTERRUP} is set. \\\\0: itype=2. \\\\0: itype=2."]
    #[inline(always)]
    pub fn match_value_interrupt(&mut self) -> crate::BitWriter<'_, FILTER_MATCH_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_MATCH_CONTROL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:7 - Configures the ecause code for matching."]
    #[inline(always)]
    pub fn match_choice_ecause(&mut self) -> crate::FieldWriter<'_, FILTER_MATCH_CONTROL_SPEC, 6> {
        <crate::FieldWriter<'_, FILTER_MATCH_CONTROL_SPEC, 6>>::new(self, 2)
    }
}
#[doc = "`FILTER_MATCH_CONTROL` register"]
pub struct FILTER_MATCH_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for FILTER_MATCH_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
