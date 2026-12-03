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
    #[doc = "Bit 0 - reg_core_0_dram0_recording_wr_1"]
    #[inline(always)]
    pub fn dram0_recording_wr_1(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - reg_core_0_dram0_recording_byteen_1"]
    #[inline(always)]
    pub fn dram0_recording_byteen_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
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
