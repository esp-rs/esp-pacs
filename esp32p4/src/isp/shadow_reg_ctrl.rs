#[doc = "Register `SHADOW_REG_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SHADOW_REG_CTRL` writer"]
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
    #[doc = "Bit 0 - Write 1 to update blc configuration register"]
    #[inline(always)]
    pub fn blc_update(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to update dpc configuration register"]
    #[inline(always)]
    pub fn dpc_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write 1 to update bf configuration register"]
    #[inline(always)]
    pub fn bf_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write 1 to update wbg configuration register"]
    #[inline(always)]
    pub fn wbg_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write 1 to update ccm configuration register"]
    #[inline(always)]
    pub fn ccm_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Write 1 to update sharp configuration register"]
    #[inline(always)]
    pub fn sharp_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Write 1 to update color configuration register"]
    #[inline(always)]
    pub fn color_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Configures shadow register update type. 0: no shadow register. 1: update every vsyn. 2: update only the next vsync after write reg_xxx_update"]
    #[inline(always)]
    pub fn shadow_update_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 to update blc configuration register"]
    #[inline(always)]
    pub fn blc_update(&mut self) -> crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC> {
        <crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to update dpc configuration register"]
    #[inline(always)]
    pub fn dpc_update(&mut self) -> crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC> {
        <crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to update bf configuration register"]
    #[inline(always)]
    pub fn bf_update(&mut self) -> crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC> {
        <crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to update wbg configuration register"]
    #[inline(always)]
    pub fn wbg_update(&mut self) -> crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC> {
        <crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to update ccm configuration register"]
    #[inline(always)]
    pub fn ccm_update(&mut self) -> crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC> {
        <crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - Write 1 to update sharp configuration register"]
    #[inline(always)]
    pub fn sharp_update(&mut self) -> crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC> {
        <crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Write 1 to update color configuration register"]
    #[inline(always)]
    pub fn color_update(&mut self) -> crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC> {
        <crate::BitWriter<'_, SHADOW_REG_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 30:31 - Configures shadow register update type. 0: no shadow register. 1: update every vsyn. 2: update only the next vsync after write reg_xxx_update"]
    #[inline(always)]
    pub fn shadow_update_sel(&mut self) -> crate::FieldWriter<'_, SHADOW_REG_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, SHADOW_REG_CTRL_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`SHADOW_REG_CTRL` register"]
pub struct SHADOW_REG_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SHADOW_REG_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
