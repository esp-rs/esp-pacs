#[doc = "Register `DMA_APB_I_3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:22 - Record the illegitimate information of Internal DMA. \\[22:6\\]: store the bits \\[18:2\\] of address. \\[5\\]: if bits \\[31:19\\] of address are 0x7ff, then the bit value is 1, otherwise it is 0. \\[4\\]: 1 means write operation, 0 means read operation. \\[3:0\\]: Internal DMA bus byte enables."]
    #[inline(always)]
    pub fn dma_apb_i_ilg_st(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x007f_ffff)
    }
}
#[doc = "`DMA_APB_I_3` register"]
pub struct DMA_APB_I_3_SPEC;
unsafe impl crate::RegisterSpec for DMA_APB_I_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
