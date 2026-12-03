#[doc = "Register `PLC_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLC_CONF0` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn good_pack_max(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn n_err_seg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11"]
    #[inline(always)]
    pub fn shift_rate(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:19"]
    #[inline(always)]
    pub fn max_slide_sample(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 20:24"]
    #[inline(always)]
    pub fn pack_len_8k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x1f) as u8)
    }
    #[doc = "Bits 25:27"]
    #[inline(always)]
    pub fn n_min_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn good_pack_max(&mut self) -> crate::FieldWriter<'_, PLC_CONF0_SPEC, 6> {
        <crate::FieldWriter<'_, PLC_CONF0_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn n_err_seg(&mut self) -> crate::FieldWriter<'_, PLC_CONF0_SPEC, 3> {
        <crate::FieldWriter<'_, PLC_CONF0_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:11"]
    #[inline(always)]
    pub fn shift_rate(&mut self) -> crate::FieldWriter<'_, PLC_CONF0_SPEC, 3> {
        <crate::FieldWriter<'_, PLC_CONF0_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bits 12:19"]
    #[inline(always)]
    pub fn max_slide_sample(&mut self) -> crate::FieldWriter<'_, PLC_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, PLC_CONF0_SPEC, 8>>::new(self, 12)
    }
    #[doc = "Bits 20:24"]
    #[inline(always)]
    pub fn pack_len_8k(&mut self) -> crate::FieldWriter<'_, PLC_CONF0_SPEC, 5> {
        <crate::FieldWriter<'_, PLC_CONF0_SPEC, 5>>::new(self, 20)
    }
    #[doc = "Bits 25:27"]
    #[inline(always)]
    pub fn n_min_err(&mut self) -> crate::FieldWriter<'_, PLC_CONF0_SPEC, 3> {
        <crate::FieldWriter<'_, PLC_CONF0_SPEC, 3>>::new(self, 25)
    }
}
#[doc = "`PLC_CONF0` register"]
pub struct PLC_CONF0_SPEC;
unsafe impl crate::RegisterSpec for PLC_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08a8_0339;
}
