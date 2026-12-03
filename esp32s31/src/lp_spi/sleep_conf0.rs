#[doc = "Register `SLEEP_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLEEP_CONF0` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn slv_wk_char0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn slv_wk_char_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:15"]
    #[inline(always)]
    pub fn slv_wk_char_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x1f) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slv_wk_mode_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn sleep_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn sleep_dis_rxfifo_wr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn sleep_wk_data_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn slv_wk_char0(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:10"]
    #[inline(always)]
    pub fn slv_wk_char_num(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 3> {
        <crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bits 11:15"]
    #[inline(always)]
    pub fn slv_wk_char_mask(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 5> {
        <crate::FieldWriter<'_, SLEEP_CONF0_SPEC, 5>>::new(self, 11)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slv_wk_mode_sel(&mut self) -> crate::BitWriter<'_, SLEEP_CONF0_SPEC> {
        <crate::BitWriter<'_, SLEEP_CONF0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn sleep_en(&mut self) -> crate::BitWriter<'_, SLEEP_CONF0_SPEC> {
        <crate::BitWriter<'_, SLEEP_CONF0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn sleep_dis_rxfifo_wr_en(&mut self) -> crate::BitWriter<'_, SLEEP_CONF0_SPEC> {
        <crate::BitWriter<'_, SLEEP_CONF0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn sleep_wk_data_sel(&mut self) -> crate::BitWriter<'_, SLEEP_CONF0_SPEC> {
        <crate::BitWriter<'_, SLEEP_CONF0_SPEC>>::new(self, 19)
    }
}
#[doc = "`SLEEP_CONF0` register"]
pub struct SLEEP_CONF0_SPEC;
unsafe impl crate::RegisterSpec for SLEEP_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0a;
}
