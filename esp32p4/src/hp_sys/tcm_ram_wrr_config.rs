#[doc = "Register `TCM_RAM_WRR_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TCM_RAM_WRR_CONFIG` writer"]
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
    #[doc = "Bits 0:2 - weight value of ibus0"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus0_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - weight value of ibus1"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus1_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - weight value of ibus2"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus2_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - weight value of ibus3"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus3_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:14 - weight value of dbus0"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus0_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 15:17 - weight value of dbus1"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus1_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20 - weight value of dbus2"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus2_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bits 21:23 - weight value of dbus3"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus3_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bits 24:26 - weight value of dma"]
    #[inline(always)]
    pub fn reg_tcm_ram_dma_wt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bit 31 - enable weighted round robin arbitration"]
    #[inline(always)]
    pub fn reg_tcm_ram_wrr_high(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - weight value of ibus0"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus0_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - weight value of ibus1"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus1_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - weight value of ibus2"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus2_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:11 - weight value of ibus3"]
    #[inline(always)]
    pub fn reg_tcm_ram_ibus3_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bits 12:14 - weight value of dbus0"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus0_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 15:17 - weight value of dbus1"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus1_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 15)
    }
    #[doc = "Bits 18:20 - weight value of dbus2"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus2_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 18)
    }
    #[doc = "Bits 21:23 - weight value of dbus3"]
    #[inline(always)]
    pub fn reg_tcm_ram_dbus3_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 21)
    }
    #[doc = "Bits 24:26 - weight value of dma"]
    #[inline(always)]
    pub fn reg_tcm_ram_dma_wt(&mut self) -> crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, TCM_RAM_WRR_CONFIG_SPEC, 3>>::new(self, 24)
    }
    #[doc = "Bit 31 - enable weighted round robin arbitration"]
    #[inline(always)]
    pub fn reg_tcm_ram_wrr_high(&mut self) -> crate::BitWriter<'_, TCM_RAM_WRR_CONFIG_SPEC> {
        <crate::BitWriter<'_, TCM_RAM_WRR_CONFIG_SPEC>>::new(self, 31)
    }
}
#[doc = "`TCM_RAM_WRR_CONFIG` register"]
pub struct TCM_RAM_WRR_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for TCM_RAM_WRR_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x826e_d93f;
}
