#[doc = "Register `DRAM0_EXCEPTION_MONITOR_4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - The second dram0's byteen status when trigger DRAM busy interrupt"]
    #[inline(always)]
    pub fn dram0_recording_byteen_1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`DRAM0_EXCEPTION_MONITOR_4` register"]
pub struct DRAM0_EXCEPTION_MONITOR_4_SPEC;
unsafe impl crate::RegisterSpec for DRAM0_EXCEPTION_MONITOR_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
