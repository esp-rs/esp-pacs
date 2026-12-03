#[doc = "Register `CORE_1_DRAM0_EXCEPTION_MONITOR_0` reader"]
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
    #[doc = "Bit 0 - reg_core_1_dram0_recording_wr_0"]
    #[inline(always)]
    pub fn core_1_dram0_recording_wr_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:16 - reg_core_1_dram0_recording_byteen_0"]
    #[inline(always)]
    pub fn core_1_dram0_recording_byteen_0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
}
#[doc = "`CORE_1_DRAM0_EXCEPTION_MONITOR_0` register"]
pub struct CORE_1_DRAM0_EXCEPTION_MONITOR_0_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_DRAM0_EXCEPTION_MONITOR_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
