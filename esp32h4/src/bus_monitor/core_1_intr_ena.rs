#[doc = "Register `CORE_1_INTR_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_INTR_ENA` writer"]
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
    #[doc = "Bit 0 - Core1 dram0 area0 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_0_rd_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Core1 dram0 area0 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_0_wr_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Core1 dram0 area1 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_1_rd_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Core1 dram0 area1 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_1_wr_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Core1 PIF area0 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_0_rd_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Core1 PIF area0 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_0_wr_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Core1 PIF area1 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_1_rd_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Core1 PIF area1 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_1_wr_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Core1 stackpoint underflow monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_sp_spill_min_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Core1 stackpoint overflow monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_sp_spill_max_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - IBUS busy monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_iram0_exception_monitor_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - DBUS busy monitor interrupt enbale"]
    #[inline(always)]
    pub fn core_1_dram0_exception_monitor_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Core1 dram0 area0 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_0_rd_intr_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Core1 dram0 area0 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_0_wr_intr_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Core1 dram0 area1 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_1_rd_intr_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Core1 dram0 area1 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_dram0_1_wr_intr_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Core1 PIF area0 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_0_rd_intr_ena(&mut self) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Core1 PIF area0 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_0_wr_intr_ena(&mut self) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Core1 PIF area1 read monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_1_rd_intr_ena(&mut self) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Core1 PIF area1 write monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_area_pif_1_wr_intr_ena(&mut self) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Core1 stackpoint underflow monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_sp_spill_min_intr_ena(&mut self) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Core1 stackpoint overflow monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_sp_spill_max_intr_ena(&mut self) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - IBUS busy monitor interrupt enable"]
    #[inline(always)]
    pub fn core_1_iram0_exception_monitor_intr_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - DBUS busy monitor interrupt enbale"]
    #[inline(always)]
    pub fn core_1_dram0_exception_monitor_intr_ena(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC> {
        <crate::BitWriter<'_, CORE_1_INTR_ENA_SPEC>>::new(self, 11)
    }
}
#[doc = "`CORE_1_INTR_ENA` register"]
pub struct CORE_1_INTR_ENA_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_INTR_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
