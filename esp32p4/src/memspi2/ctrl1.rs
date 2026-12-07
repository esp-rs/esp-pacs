#[doc = "Register `CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL1` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn ar_size0_1_support_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn aw_size0_1_support_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rresp_ecc_err_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn ar_splice_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn aw_splice_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn ram0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn dual_ram_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn fast_write_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn clk_mode(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn ar_size0_1_support_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn aw_size0_1_support_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rresp_ecc_err_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn ar_splice_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn aw_splice_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn ram0_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn dual_ram_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn fast_write_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn rxfifo_rst(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn txfifo_rst(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTRL1` register"]
pub struct CTRL1_SPEC;
unsafe impl crate::RegisterSpec for CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
