#[doc = "Register `CORE_0_DRAM0_PMS_MONITOR_2` reader"]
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
    #[doc = "Bit 0 - core_0_dram0_pms_monitor_violate_intr"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_intr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - core_0_dram0_pms_monitor_violate_status_lock"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - core_0_dram0_pms_monitor_violate_status_world"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_world(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:27 - core_0_dram0_pms_monitor_violate_status_addr"]
    #[inline(always)]
    pub fn core_0_dram0_pms_monitor_violate_status_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 4) & 0x00ff_ffff)
    }
}
#[doc = "`CORE_0_DRAM0_PMS_MONITOR_2` register"]
pub struct CORE_0_DRAM0_PMS_MONITOR_2_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_DRAM0_PMS_MONITOR_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
