#[doc = "Register `IRAM0_EXCEPTION_MONITOR_1` reader"]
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
    #[doc = "Bits 0:23 - The second iram0's addr\\[25:2\\] status when trigger IRAM busy interrupt"]
    #[inline(always)]
    pub fn iram0_recording_addr_1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bit 24 - The second iram0's wr status when trigger IRAM busy interrupt"]
    #[inline(always)]
    pub fn iram0_recording_wr_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - The second iram0's loadstore status when trigger IRAM busy interrupt"]
    #[inline(always)]
    pub fn iram0_recording_loadstore_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
#[doc = "`IRAM0_EXCEPTION_MONITOR_1` register"]
pub struct IRAM0_EXCEPTION_MONITOR_1_SPEC;
unsafe impl crate::RegisterSpec for IRAM0_EXCEPTION_MONITOR_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
