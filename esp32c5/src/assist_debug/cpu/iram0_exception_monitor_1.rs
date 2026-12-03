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
    #[doc = "Bits 0:29 - reg_core_0_iram0_recording_addr_1"]
    #[inline(always)]
    pub fn iram0_recording_addr_1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x3fff_ffff)
    }
    #[doc = "Bit 30 - reg_core_0_iram0_recording_wr_1"]
    #[inline(always)]
    pub fn iram0_recording_wr_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_core_0_iram0_recording_loadstore_1"]
    #[inline(always)]
    pub fn iram0_recording_loadstore_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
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
