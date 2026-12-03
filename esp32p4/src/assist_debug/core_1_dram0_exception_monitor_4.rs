#[doc = "Register `CORE_1_DRAM0_EXCEPTION_MONITOR_4` reader"]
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
    #[doc = "Bits 0:23 - reg_core_1_dram0_recording_addr_1"]
    #[inline(always)]
    pub fn core_1_dram0_recording_addr_1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
#[doc = "`CORE_1_DRAM0_EXCEPTION_MONITOR_4` register"]
pub struct CORE_1_DRAM0_EXCEPTION_MONITOR_4_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_DRAM0_EXCEPTION_MONITOR_4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
