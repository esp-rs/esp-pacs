#[doc = "Register `POWER_VDD_FLASH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_VDD_FLASH` writer"]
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
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_sw_en_tiel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_sw_en_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:28 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_wait_target(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x0f) as u8)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_tiel_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_tiel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_sw_en_tiel(&mut self) -> crate::BitWriter<'_, POWER_VDD_FLASH_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_FLASH_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_power_sel(&mut self) -> crate::BitWriter<'_, POWER_VDD_FLASH_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_FLASH_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_sw_en_power_sel(&mut self) -> crate::BitWriter<'_, POWER_VDD_FLASH_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_FLASH_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:28 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_wait_target(&mut self) -> crate::FieldWriter<'_, POWER_VDD_FLASH_SPEC, 4> {
        <crate::FieldWriter<'_, POWER_VDD_FLASH_SPEC, 4>>::new(self, 25)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_tiel_en(&mut self) -> crate::BitWriter<'_, POWER_VDD_FLASH_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_FLASH_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_tiel(&mut self) -> crate::BitWriter<'_, POWER_VDD_FLASH_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_FLASH_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn flash_ldo_sw_update(&mut self) -> crate::BitWriter<'_, POWER_VDD_FLASH_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_FLASH_SPEC>>::new(self, 31)
    }
}
#[doc = "`POWER_VDD_FLASH` register"]
pub struct POWER_VDD_FLASH_SPEC;
unsafe impl crate::RegisterSpec for POWER_VDD_FLASH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1e00_0000;
}
