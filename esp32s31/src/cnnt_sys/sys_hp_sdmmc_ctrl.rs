#[doc = "Register `SYS_HP_SDMMC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_HP_SDMMC_CTRL` writer"]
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
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn sys_sdmmc_ahb2axi_post_write_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn sys_sdmmc_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sys_sdmmc_force_norst(&self) -> crate::BitReader {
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
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn sys_sdmmc_ahb2axi_post_write_en(
        &mut self,
    ) -> crate::BitWriter<'_, SYS_HP_SDMMC_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_HP_SDMMC_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn sys_sdmmc_rst_en(&mut self) -> crate::BitWriter<'_, SYS_HP_SDMMC_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_HP_SDMMC_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sys_sdmmc_force_norst(&mut self) -> crate::BitWriter<'_, SYS_HP_SDMMC_CTRL_SPEC> {
        <crate::BitWriter<'_, SYS_HP_SDMMC_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`SYS_HP_SDMMC_CTRL` register"]
pub struct SYS_HP_SDMMC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SYS_HP_SDMMC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
