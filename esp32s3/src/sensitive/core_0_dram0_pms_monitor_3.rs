#[doc = "Register `CORE_0_DRAM0_PMS_MONITOR_3` reader"]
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
    #[doc = "Bit 0 - recorded core0 dram0 wr status, 1 means store, 0 means load."]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_wr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:16 - recorded core0 dram0 byteen status."]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_byteen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
}
#[doc = "`CORE_0_DRAM0_PMS_MONITOR_3` register"]
pub struct CORE_0_DRAM0_PMS_MONITOR_3_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_DRAM0_PMS_MONITOR_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
