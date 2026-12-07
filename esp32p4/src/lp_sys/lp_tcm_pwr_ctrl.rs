#[doc = "Register `LP_TCM_PWR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_TCM_PWR_CTRL` writer"]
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
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn lp_tcm_rom_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn lp_tcm_ram_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn lp_tcm_rom_clk_force_on(&mut self) -> crate::BitWriter<'_, LP_TCM_PWR_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_TCM_PWR_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn lp_tcm_ram_clk_force_on(&mut self) -> crate::BitWriter<'_, LP_TCM_PWR_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_TCM_PWR_CTRL_SPEC>>::new(self, 7)
    }
}
#[doc = "`LP_TCM_PWR_CTRL` register"]
pub struct LP_TCM_PWR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LP_TCM_PWR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
