#[doc = "Register `DRAM0_EXCEPTION_MONITOR_2` reader"]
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
    #[doc = "Bits 0:31 - The first dram0's PC status when trigger DRAM busy interrupt"]
    #[inline(always)]
    pub fn dram0_recording_pc_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DRAM0_EXCEPTION_MONITOR_2` register"]
pub struct DRAM0_EXCEPTION_MONITOR_2_SPEC;
unsafe impl crate::RegisterSpec for DRAM0_EXCEPTION_MONITOR_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0xffff_ffff;
}
