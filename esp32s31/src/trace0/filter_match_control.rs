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
    #[doc = "Bits 0:1 - Select match which privilege level when \\hyperref\\[fielddesc:TRACEMATCHPRIVILEGE\\]{TRACE_MATCH_PRIVILEGE} is set. \\\\2'b11: machine mode. \\\\2'b0: user mode. \\\\2'b01: supervisor mode"]
    #[inline(always)]
    pub fn match_choice_privilege(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Select which match which itype when \\hyperref\\[fielddesc:TRACEMATCHINTERRUPT\\]{TRACE_MATCH_INTERRUP} is set. \\\\1: match itype of 2. \\\\0: match itype of 1."]
    #[inline(always)]
    pub fn match_value_interrupt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:8 - specified which ecause matched."]
    #[inline(always)]
    pub fn match_choice_ecause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Select match which privilege level when \\hyperref\\[fielddesc:TRACEMATCHPRIVILEGE\\]{TRACE_MATCH_PRIVILEGE} is set. \\\\2'b11: machine mode. \\\\2'b0: user mode. \\\\2'b01: supervisor mode"]
    #[inline(always)]
    pub fn match_choice_privilege(
        &mut self,
    ) -> crate::FieldWriter<'_, FILTER_MATCH_CONTROL_SPEC, 2> {
        <crate::FieldWriter<'_, FILTER_MATCH_CONTROL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Select which match which itype when \\hyperref\\[fielddesc:TRACEMATCHINTERRUPT\\]{TRACE_MATCH_INTERRUP} is set. \\\\1: match itype of 2. \\\\0: match itype of 1."]
    #[inline(always)]
    pub fn match_value_interrupt(&mut self) -> crate::BitWriter<'_, FILTER_MATCH_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_MATCH_CONTROL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:8 - specified which ecause matched."]
    #[inline(always)]
    pub fn match_choice_ecause(&mut self) -> crate::FieldWriter<'_, FILTER_MATCH_CONTROL_SPEC, 6> {
        <crate::FieldWriter<'_, FILTER_MATCH_CONTROL_SPEC, 6>>::new(self, 3)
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
