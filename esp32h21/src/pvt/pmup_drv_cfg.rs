#[doc = "Register `PMUP_DRV_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PMUP_DRV_CFG` writer"]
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
    #[doc = "Bit 8 - needs desc"]
    #[inline(always)]
    pub fn bypass_efuse_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - configure pvt charge xpd"]
    #[inline(always)]
    pub fn pump_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - force register clken"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:14 - configure cmd4 drv"]
    #[inline(always)]
    pub fn pump_drv4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x0f) as u8)
    }
    #[doc = "Bits 15:18 - configure cmd3 drv"]
    #[inline(always)]
    pub fn pump_drv3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x0f) as u8)
    }
    #[doc = "Bits 19:22 - configure cmd2 drv"]
    #[inline(always)]
    pub fn pump_drv2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bits 23:26 - configure cmd1 drv"]
    #[inline(always)]
    pub fn pump_drv1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x0f) as u8)
    }
    #[doc = "Bits 27:30 - configure cmd0 drv"]
    #[inline(always)]
    pub fn pump_drv0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 8 - needs desc"]
    #[inline(always)]
    pub fn bypass_efuse_ctrl(&mut self) -> crate::BitWriter<'_, PMUP_DRV_CFG_SPEC> {
        <crate::BitWriter<'_, PMUP_DRV_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - configure pvt charge xpd"]
    #[inline(always)]
    pub fn pump_en(&mut self) -> crate::BitWriter<'_, PMUP_DRV_CFG_SPEC> {
        <crate::BitWriter<'_, PMUP_DRV_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - force register clken"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, PMUP_DRV_CFG_SPEC> {
        <crate::BitWriter<'_, PMUP_DRV_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:14 - configure cmd4 drv"]
    #[inline(always)]
    pub fn pump_drv4(&mut self) -> crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4>>::new(self, 11)
    }
    #[doc = "Bits 15:18 - configure cmd3 drv"]
    #[inline(always)]
    pub fn pump_drv3(&mut self) -> crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4>>::new(self, 15)
    }
    #[doc = "Bits 19:22 - configure cmd2 drv"]
    #[inline(always)]
    pub fn pump_drv2(&mut self) -> crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4>>::new(self, 19)
    }
    #[doc = "Bits 23:26 - configure cmd1 drv"]
    #[inline(always)]
    pub fn pump_drv1(&mut self) -> crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bits 27:30 - configure cmd0 drv"]
    #[inline(always)]
    pub fn pump_drv0(&mut self) -> crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, PMUP_DRV_CFG_SPEC, 4>>::new(self, 27)
    }
}
#[doc = "`PMUP_DRV_CFG` register"]
pub struct PMUP_DRV_CFG_SPEC;
unsafe impl crate::RegisterSpec for PMUP_DRV_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
