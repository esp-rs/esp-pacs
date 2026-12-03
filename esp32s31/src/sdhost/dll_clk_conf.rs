#[doc = "Register `DLL_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DLL_CLK_CONF` writer"]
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
    #[doc = "Bit 0 - Clock enable of cclk_in_slf when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_slf_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Clock enable of cclk_in_drv when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_drv_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Clock enable of cclk_in_sam when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_sam_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:8 - It's used to control the phase of cclk_in_slf when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_slf_phase(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x3f) as u8)
    }
    #[doc = "Bits 9:14 - It's used to control the phase of cclk_in_drv when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_drv_phase(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x3f) as u8)
    }
    #[doc = "Bits 15:20 - It's used to control the phase of cclk_in_sam when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_sam_phase(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Clock enable of cclk_in_slf when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_slf_en(&mut self) -> crate::BitWriter<'_, DLL_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, DLL_CLK_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Clock enable of cclk_in_drv when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_drv_en(&mut self) -> crate::BitWriter<'_, DLL_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, DLL_CLK_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Clock enable of cclk_in_sam when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_sam_en(&mut self) -> crate::BitWriter<'_, DLL_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, DLL_CLK_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:8 - It's used to control the phase of cclk_in_slf when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_slf_phase(&mut self) -> crate::FieldWriter<'_, DLL_CLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, DLL_CLK_CONF_SPEC, 6>>::new(self, 3)
    }
    #[doc = "Bits 9:14 - It's used to control the phase of cclk_in_drv when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_drv_phase(&mut self) -> crate::FieldWriter<'_, DLL_CLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, DLL_CLK_CONF_SPEC, 6>>::new(self, 9)
    }
    #[doc = "Bits 15:20 - It's used to control the phase of cclk_in_sam when ULTRA_HIGH_SPEED_MODE==1."]
    #[inline(always)]
    pub fn dll_cclk_in_sam_phase(&mut self) -> crate::FieldWriter<'_, DLL_CLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, DLL_CLK_CONF_SPEC, 6>>::new(self, 15)
    }
}
#[doc = "`DLL_CLK_CONF` register"]
pub struct DLL_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for DLL_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
