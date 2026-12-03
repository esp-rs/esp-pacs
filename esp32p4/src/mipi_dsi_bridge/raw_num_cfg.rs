#[doc = "Register `RAW_NUM_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RAW_NUM_CFG` writer"]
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
    #[doc = "Bits 0:21 - this field configures number of total pix bits/64"]
    #[inline(always)]
    pub fn raw_num_total(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bit 22 - this field configures whether the total pix bits is a multiple of 64bits. 0: align to 64-bit, 1: unalign to 64-bit"]
    #[inline(always)]
    pub fn unalign_64bit_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - this field configures number of total pix bits/64"]
    #[inline(always)]
    pub fn raw_num_total(&mut self) -> crate::FieldWriter<'_, RAW_NUM_CFG_SPEC, 22, u32> {
        <crate::FieldWriter<'_, RAW_NUM_CFG_SPEC, 22, u32>>::new(self, 0)
    }
    #[doc = "Bit 22 - this field configures whether the total pix bits is a multiple of 64bits. 0: align to 64-bit, 1: unalign to 64-bit"]
    #[inline(always)]
    pub fn unalign_64bit_en(&mut self) -> crate::BitWriter<'_, RAW_NUM_CFG_SPEC> {
        <crate::BitWriter<'_, RAW_NUM_CFG_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 31 - this bit configures enable of reload reg_raw_num_total to internal cnt. 0: disable, 1: enable. valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn raw_num_total_set(&mut self) -> crate::BitWriter<'_, RAW_NUM_CFG_SPEC> {
        <crate::BitWriter<'_, RAW_NUM_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`RAW_NUM_CFG` register"]
pub struct RAW_NUM_CFG_SPEC;
unsafe impl crate::RegisterSpec for RAW_NUM_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_8400;
}
