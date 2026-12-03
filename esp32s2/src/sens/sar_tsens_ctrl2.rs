#[doc = "Register `SAR_TSENS_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TSENS_CTRL2` writer"]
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
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn tsens_xpd_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tsens_xpd_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tsens_clk_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Enable temperature sensor clock."]
    #[inline(always)]
    pub fn tsens_clkgate_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Reset temperature sensor."]
    #[inline(always)]
    pub fn tsens_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn tsens_xpd_wait(&mut self) -> crate::FieldWriter<'_, SAR_TSENS_CTRL2_SPEC, 12, u16> {
        <crate::FieldWriter<'_, SAR_TSENS_CTRL2_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:13"]
    #[inline(always)]
    pub fn tsens_xpd_force(&mut self) -> crate::FieldWriter<'_, SAR_TSENS_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_TSENS_CTRL2_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tsens_clk_inv(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL2_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Enable temperature sensor clock."]
    #[inline(always)]
    pub fn tsens_clkgate_en(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL2_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Reset temperature sensor."]
    #[inline(always)]
    pub fn tsens_reset(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL2_SPEC>>::new(self, 16)
    }
}
#[doc = "`SAR_TSENS_CTRL2` register"]
pub struct SAR_TSENS_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_TSENS_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4002;
}
