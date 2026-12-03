#[doc = "Register `DRAM0_EXCEPTION_MONITOR_0` reader"]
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
    #[doc = "Bits 0:23 - reg_core_0_dram0_recording_addr_0"]
    #[inline(always)]
    pub fn dram0_recording_addr_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bit 24 - reg_core_0_dram0_recording_wr_0"]
    #[inline(always)]
    pub fn dram0_recording_wr_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:28 - reg_core_0_dram0_recording_byteen_0"]
    #[inline(always)]
    pub fn dram0_recording_byteen_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x0f) as u8)
    }
}
#[doc = "`DRAM0_EXCEPTION_MONITOR_0` register"]
pub struct DRAM0_EXCEPTION_MONITOR_0_SPEC;
unsafe impl crate::RegisterSpec for DRAM0_EXCEPTION_MONITOR_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
