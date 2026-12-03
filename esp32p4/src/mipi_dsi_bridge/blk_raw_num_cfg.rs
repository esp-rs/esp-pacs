#[doc = "Register `BLK_RAW_NUM_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLK_RAW_NUM_CFG` writer"]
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
    #[doc = "Bits 0:21 - this field configures number of total block pix bits/64"]
    #[inline(always)]
    pub fn blk_raw_num_total(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - this field configures number of total block pix bits/64"]
    #[inline(always)]
    pub fn blk_raw_num_total(&mut self) -> crate::FieldWriter<'_, BLK_RAW_NUM_CFG_SPEC, 22, u32> {
        <crate::FieldWriter<'_, BLK_RAW_NUM_CFG_SPEC, 22, u32>>::new(self, 0)
    }
    #[doc = "Bit 31 - write 1 to reload reg_blk_raw_num_total to internal cnt"]
    #[inline(always)]
    pub fn blk_raw_num_total_set(&mut self) -> crate::BitWriter<'_, BLK_RAW_NUM_CFG_SPEC> {
        <crate::BitWriter<'_, BLK_RAW_NUM_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`BLK_RAW_NUM_CFG` register"]
pub struct BLK_RAW_NUM_CFG_SPEC;
unsafe impl crate::RegisterSpec for BLK_RAW_NUM_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_8400;
}
