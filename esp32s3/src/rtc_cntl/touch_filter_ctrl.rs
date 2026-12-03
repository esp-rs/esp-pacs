#[doc = "Register `TOUCH_FILTER_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_FILTER_CTRL` writer"]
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
    #[doc = "Bit 7 - bypass neg noise thres"]
    #[inline(always)]
    pub fn touch_bypass_neg_noise_thres(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - bypaas noise thres"]
    #[inline(always)]
    pub fn touch_bypass_noise_thres(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:10 - smooth filter factor"]
    #[inline(always)]
    pub fn touch_smooth_lvl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bits 11:14 - touch jitter step"]
    #[inline(always)]
    pub fn touch_jitter_step(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x0f) as u8)
    }
    #[doc = "Bits 15:18 - negative threshold counter limit"]
    #[inline(always)]
    pub fn touch_neg_noise_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x0f) as u8)
    }
    #[doc = "Bits 19:20 - neg noise thres"]
    #[inline(always)]
    pub fn touch_neg_noise_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 3) as u8)
    }
    #[doc = "Bits 21:22 - noise thres"]
    #[inline(always)]
    pub fn touch_noise_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:24 - hysteresis"]
    #[inline(always)]
    pub fn touch_hysteresis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:27 - debounce counter"]
    #[inline(always)]
    pub fn touch_debounce(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bits 28:30 - 0: IIR ? 1: IIR ? 2: IIR 1/8 3: Jitter"]
    #[inline(always)]
    pub fn touch_filter_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - touch filter enable"]
    #[inline(always)]
    pub fn touch_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 7 - bypass neg noise thres"]
    #[inline(always)]
    pub fn touch_bypass_neg_noise_thres(&mut self) -> crate::BitWriter<'_, TOUCH_FILTER_CTRL_SPEC> {
        <crate::BitWriter<'_, TOUCH_FILTER_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - bypaas noise thres"]
    #[inline(always)]
    pub fn touch_bypass_noise_thres(&mut self) -> crate::BitWriter<'_, TOUCH_FILTER_CTRL_SPEC> {
        <crate::BitWriter<'_, TOUCH_FILTER_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:10 - smooth filter factor"]
    #[inline(always)]
    pub fn touch_smooth_lvl(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bits 11:14 - touch jitter step"]
    #[inline(always)]
    pub fn touch_jitter_step(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 4>>::new(self, 11)
    }
    #[doc = "Bits 15:18 - negative threshold counter limit"]
    #[inline(always)]
    pub fn touch_neg_noise_limit(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 4>>::new(self, 15)
    }
    #[doc = "Bits 19:20 - neg noise thres"]
    #[inline(always)]
    pub fn touch_neg_noise_thres(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2>>::new(self, 19)
    }
    #[doc = "Bits 21:22 - noise thres"]
    #[inline(always)]
    pub fn touch_noise_thres(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2>>::new(self, 21)
    }
    #[doc = "Bits 23:24 - hysteresis"]
    #[inline(always)]
    pub fn touch_hysteresis(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 2>>::new(self, 23)
    }
    #[doc = "Bits 25:27 - debounce counter"]
    #[inline(always)]
    pub fn touch_debounce(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 3>>::new(self, 25)
    }
    #[doc = "Bits 28:30 - 0: IIR ? 1: IIR ? 2: IIR 1/8 3: Jitter"]
    #[inline(always)]
    pub fn touch_filter_mode(&mut self) -> crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_FILTER_CTRL_SPEC, 3>>::new(self, 28)
    }
    #[doc = "Bit 31 - touch filter enable"]
    #[inline(always)]
    pub fn touch_filter_en(&mut self) -> crate::BitWriter<'_, TOUCH_FILTER_CTRL_SPEC> {
        <crate::BitWriter<'_, TOUCH_FILTER_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`TOUCH_FILTER_CTRL` register"]
pub struct TOUCH_FILTER_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_FILTER_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x96aa_8800;
}
