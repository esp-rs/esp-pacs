#[doc = "Register `EWL_ERP_FAULT_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EWL_ERP_FAULT_STATE` writer"]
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
    #[doc = "Bits 0:7 - Error warning limit. If error warning limit is reached interrupt can be generated. Error warning limit indicates heavily disturbed bus."]
    #[inline(always)]
    pub fn ew_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Error Passive Limit. When one of error counters (REC/TEC) exceeds this value, Fault confinement state changes to error-passive."]
    #[inline(always)]
    pub fn erp_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Represents the fault state of error active."]
    #[inline(always)]
    pub fn era(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents the fault state of error passive."]
    #[inline(always)]
    pub fn erp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents the fault state of bus off."]
    #[inline(always)]
    pub fn bof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Error warning limit. If error warning limit is reached interrupt can be generated. Error warning limit indicates heavily disturbed bus."]
    #[inline(always)]
    pub fn ew_limit(&mut self) -> crate::FieldWriter<'_, EWL_ERP_FAULT_STATE_SPEC, 8> {
        <crate::FieldWriter<'_, EWL_ERP_FAULT_STATE_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Error Passive Limit. When one of error counters (REC/TEC) exceeds this value, Fault confinement state changes to error-passive."]
    #[inline(always)]
    pub fn erp_limit(&mut self) -> crate::FieldWriter<'_, EWL_ERP_FAULT_STATE_SPEC, 8> {
        <crate::FieldWriter<'_, EWL_ERP_FAULT_STATE_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`EWL_ERP_FAULT_STATE` register"]
pub struct EWL_ERP_FAULT_STATE_SPEC;
unsafe impl crate::RegisterSpec for EWL_ERP_FAULT_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0004_8060;
}
