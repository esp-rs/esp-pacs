#[doc = "Register `LP_RST_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_RST_CTRL` writer"]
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
    #[doc = "Bit 0 - analog source reset bypass : wdt,brown out,super wdt,glitch"]
    #[inline(always)]
    pub fn ana_rst_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - system source reset bypass : software reset,hp wdt,lp wdt,efuse"]
    #[inline(always)]
    pub fn sys_rst_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - efuse force no reset control"]
    #[inline(always)]
    pub fn efuse_force_norst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - analog source reset bypass : wdt,brown out,super wdt,glitch"]
    #[inline(always)]
    pub fn ana_rst_bypass(&mut self) -> crate::BitWriter<'_, LP_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_RST_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - system source reset bypass : software reset,hp wdt,lp wdt,efuse"]
    #[inline(always)]
    pub fn sys_rst_bypass(&mut self) -> crate::BitWriter<'_, LP_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_RST_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - efuse force no reset control"]
    #[inline(always)]
    pub fn efuse_force_norst(&mut self) -> crate::BitWriter<'_, LP_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_RST_CTRL_SPEC>>::new(self, 2)
    }
}
#[doc = "`LP_RST_CTRL` register"]
pub struct LP_RST_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LP_RST_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
