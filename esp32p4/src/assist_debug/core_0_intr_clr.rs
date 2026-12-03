#[doc = "Register `CORE_0_INTR_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Core0 dram0 area0 read monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_rd_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Core0 dram0 area0 write monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_wr_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Core0 dram0 area1 read monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_rd_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Core0 dram0 area1 write monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_wr_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Core0 PIF area0 read monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_pif_0_rd_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Core0 PIF area0 write monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_pif_0_wr_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Core0 PIF area1 read monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_pif_1_rd_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Core0 PIF area1 write monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_area_pif_1_wr_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Core0 stackpoint underflow monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_sp_spill_min_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Core0 stackpoint overflow monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_sp_spill_max_clr(&mut self) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - IBUS busy monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_iram0_exception_monitor_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - DBUS busy monitor interrupt clr"]
    #[inline(always)]
    pub fn core_0_dram0_exception_monitor_clr(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC> {
        <crate::BitWriter<'_, CORE_0_INTR_CLR_SPEC>>::new(self, 11)
    }
}
#[doc = "`CORE_0_INTR_CLR` register"]
pub struct CORE_0_INTR_CLR_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_INTR_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
