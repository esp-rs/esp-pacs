#[doc = "Register `POWER_VDD_IO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_VDD_IO` writer"]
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
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn io_ldo_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn io_ldo_sw_en_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn io_ldo_power_sel(&mut self) -> crate::BitWriter<'_, POWER_VDD_IO_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_IO_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn io_ldo_sw_en_power_sel(&mut self) -> crate::BitWriter<'_, POWER_VDD_IO_SPEC> {
        <crate::BitWriter<'_, POWER_VDD_IO_SPEC>>::new(self, 24)
    }
}
#[doc = "`POWER_VDD_IO` register"]
pub struct POWER_VDD_IO_SPEC;
unsafe impl crate::RegisterSpec for POWER_VDD_IO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
