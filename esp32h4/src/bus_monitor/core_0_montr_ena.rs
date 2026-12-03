#[doc = "Register `CORE_0_MONTR_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_0_MONTR_ENA` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether to monitor read operations in region 0 by the Data bus. \\\\ 0: Not monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_rd_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to monitor write operations in region 0 by the Data bus.\\\\ 0: Not monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_wr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to monitor read operations in region 1 by the Data bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_rd_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether to monitor write operations in region 1 by the Data bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_wr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to monitor read operations in region 0 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_0_rd_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether to monitor write operations in region 0 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_0_wr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether to monitor read operations in region 1 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_1_rd_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether to monitor write operations in region 1 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_1_wr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether to monitor SP exceeding the lower bound address of SP monitored region.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_sp_spill_min_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether to monitor SP exceeding the upper bound address of SP monitored region.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_sp_spill_max_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - IBUS busy monitor enable"]
    #[inline(always)]
    pub fn core_0_iram0_exception_monitor_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - DBUS busy monitor enbale"]
    #[inline(always)]
    pub fn core_0_dram0_exception_monitor_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - trace lockup monitor enbale"]
    #[inline(always)]
    pub fn core_0_trace_lockup_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to monitor read operations in region 0 by the Data bus. \\\\ 0: Not monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_rd_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to monitor write operations in region 0 by the Data bus.\\\\ 0: Not monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_0_wr_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to monitor read operations in region 1 by the Data bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_rd_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether to monitor write operations in region 1 by the Data bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_dram0_1_wr_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to monitor read operations in region 0 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_0_rd_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether to monitor write operations in region 0 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_0_wr_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether to monitor read operations in region 1 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_1_rd_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether to monitor write operations in region 1 by the Peripheral bus.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_area_pif_1_wr_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether to monitor SP exceeding the lower bound address of SP monitored region.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_sp_spill_min_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether to monitor SP exceeding the upper bound address of SP monitored region.\\\\ 0: Not Monitor\\\\ 1: Monitor\\\\"]
    #[inline(always)]
    pub fn core_0_sp_spill_max_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - IBUS busy monitor enable"]
    #[inline(always)]
    pub fn core_0_iram0_exception_monitor_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - DBUS busy monitor enbale"]
    #[inline(always)]
    pub fn core_0_dram0_exception_monitor_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - trace lockup monitor enbale"]
    #[inline(always)]
    pub fn core_0_trace_lockup_ena(&mut self) -> crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_0_MONTR_ENA_SPEC>>::new(self, 12)
    }
}
#[doc = "`CORE_0_MONTR_ENA` register"]
pub struct CORE_0_MONTR_ENA_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_MONTR_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
