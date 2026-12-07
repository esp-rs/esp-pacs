#[doc = "Register `CORE_1_DRAM0_PMS_MONITOR_2` reader"]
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
    #[doc = "Bit 0 - recorded core1 dram0 permission monitor interrupt status."]
    #[inline(always)]
    pub fn core_1_dram0_pms_monitor_violate_intr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - recorded core1 dram0 lock status, 1 means s32c1i access."]
    #[inline(always)]
    pub fn core_1_dram0_pms_monitor_violate_status_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - recorded core1 dram0 world status, 0x1 means world0, 0x2 means world1."]
    #[inline(always)]
    pub fn core_1_dram0_pms_monitor_violate_status_world(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:25 - recorded core1 dram0 address\\[25:4\\] status when core1 dram0 violated permission,the real address is 0x3c000000+addr*16"]
    #[inline(always)]
    pub fn core_1_dram0_pms_monitor_violate_status_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 4) & 0x003f_ffff)
    }
}
#[doc = "`CORE_1_DRAM0_PMS_MONITOR_2` register"]
pub struct CORE_1_DRAM0_PMS_MONITOR_2_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_DRAM0_PMS_MONITOR_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
