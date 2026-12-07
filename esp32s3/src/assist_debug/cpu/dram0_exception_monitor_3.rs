#[doc = "Register `DRAM0_EXCEPTION_MONITOR_3` reader"]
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
    #[doc = "Bits 0:21 - The second dram0's addr\\[25:4\\] status when trigger DRAM busy interrupt"]
    #[inline(always)]
    pub fn dram0_recording_addr_1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bit 22 - The second dram0's wr status when trigger DRAM busy interrupt"]
    #[inline(always)]
    pub fn dram0_recording_wr_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
#[doc = "`DRAM0_EXCEPTION_MONITOR_3` register"]
pub struct DRAM0_EXCEPTION_MONITOR_3_SPEC;
unsafe impl crate::RegisterSpec for DRAM0_EXCEPTION_MONITOR_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
