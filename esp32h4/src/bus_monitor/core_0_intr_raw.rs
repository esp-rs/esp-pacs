#[doc = "Register `CORE_0_INTR_RAW` reader"]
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
    #[doc = "Bit 0 - The raw interrupt status of read operations in region 0 by Data bus."]
    #[inline(always)]
    pub fn core_0_area_dram0_0_rd_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw interrupt status of write operations in region 0 by Data bus."]
    #[inline(always)]
    pub fn core_0_area_dram0_0_wr_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The raw interrupt status of read operations in region 1 by Data bus."]
    #[inline(always)]
    pub fn core_0_area_dram0_1_rd_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The raw interrupt status of write operations in region 1 by Data bus."]
    #[inline(always)]
    pub fn core_0_area_dram0_1_wr_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The raw interrupt status of read operations in region 0 by Peripheral bus."]
    #[inline(always)]
    pub fn core_0_area_pif_0_rd_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The raw interrupt status of write operations in region 0 by Peripheral bus."]
    #[inline(always)]
    pub fn core_0_area_pif_0_wr_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The raw interrupt status of read operations in region 1 by Peripheral bus."]
    #[inline(always)]
    pub fn core_0_area_pif_1_rd_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The raw interrupt status of write operations in region 1 by Peripheral bus."]
    #[inline(always)]
    pub fn core_0_area_pif_1_wr_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The raw interrupt status of SP exceeding the lower bound address of SP monitored region."]
    #[inline(always)]
    pub fn core_0_sp_spill_min_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The raw interrupt status of SP exceeding the upper bound address of SP monitored region."]
    #[inline(always)]
    pub fn core_0_sp_spill_max_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - IBUS busy monitor interrupt status"]
    #[inline(always)]
    pub fn core_0_iram0_exception_monitor_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - DBUS busy monitor initerrupt status"]
    #[inline(always)]
    pub fn core_0_dram0_exception_monitor_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
#[doc = "`CORE_0_INTR_RAW` register"]
pub struct CORE_0_INTR_RAW_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_INTR_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
