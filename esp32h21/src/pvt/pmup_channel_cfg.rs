#[doc = "Register `PMUP_CHANNEL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PMUP_CHANNEL_CFG` writer"]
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
    #[doc = "Bits 7:11 - configure cmd4 code"]
    #[inline(always)]
    pub fn pump_channel_code4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bits 12:16 - configure cmd3 code"]
    #[inline(always)]
    pub fn pump_channel_code3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x1f) as u8)
    }
    #[doc = "Bits 17:21 - configure cmd2 code"]
    #[inline(always)]
    pub fn pump_channel_code2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:26 - configure cmd1 code"]
    #[inline(always)]
    pub fn pump_channel_code1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - configure cmd0 code"]
    #[inline(always)]
    pub fn pump_channel_code0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 7:11 - configure cmd4 code"]
    #[inline(always)]
    pub fn pump_channel_code4(&mut self) -> crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5> {
        <crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5>>::new(self, 7)
    }
    #[doc = "Bits 12:16 - configure cmd3 code"]
    #[inline(always)]
    pub fn pump_channel_code3(&mut self) -> crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5> {
        <crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5>>::new(self, 12)
    }
    #[doc = "Bits 17:21 - configure cmd2 code"]
    #[inline(always)]
    pub fn pump_channel_code2(&mut self) -> crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5> {
        <crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bits 22:26 - configure cmd1 code"]
    #[inline(always)]
    pub fn pump_channel_code1(&mut self) -> crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5> {
        <crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5>>::new(self, 22)
    }
    #[doc = "Bits 27:31 - configure cmd0 code"]
    #[inline(always)]
    pub fn pump_channel_code0(&mut self) -> crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5> {
        <crate::FieldWriter<'_, PMUP_CHANNEL_CFG_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`PMUP_CHANNEL_CFG` register"]
pub struct PMUP_CHANNEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for PMUP_CHANNEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
