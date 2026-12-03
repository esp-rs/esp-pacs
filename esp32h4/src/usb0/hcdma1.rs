#[doc = "Register `HCDMA1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HCDMA1` writer"]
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
    #[doc = "Bits 0:31 - In Buffer DMA Mode: \\[31:0\\]: DMA Address (DMAAddr) This field holds the start address in the external memory from which the data for the endpoint must be fetched or to which it must be stored. This register is incremented on every AHB transaction. Reset: X if not programmed as the register is in SPRAM. In Scatter-Gather DMA (DescDMA) Mode for Non-Isochronous: \\[31:9\\]: DMA Address (DMAAddr) The start address must be 512-bytes aligned. This field holds the start address of the 512 bytes page. The first descriptor in the list should be located in this address. The first descriptor may be or may not be ready. The core starts processing the list from the CTD value. \\[8:3\\]: Current Transfer Desc(CTD) This value is in terms of number of descriptors. The values can be from 0 to 63. - 0 - 1 descriptor. - 63 - 64 descriptors. This field indicates the current descriptor processed in the list. This field is updated both by application and the core. For example, if the application enables the channel after programming CTD=5, then the core will start processing the sixth descriptor. The address is obtained by adding a value of (8bytes*5=) 40(decimal) to DMAAddr. Reset: 6'h0 \\[2:0\\]: Reserved In Scatter-Gather DMA (DescDMA) Mode for Isochronous: \\[31:N\\]: DMA Address (DMAAddr) The start address must be 512-bytes aligned. This field holds the address of the 2*(nTD+1) bytes of locations in which the isochronous descriptors are present where N is based on nTD as follows: - \\[31:N\\]: Base Address - \\[N-1:3\\]: Offset - \\[2:0\\]: 000 For HS ISOC, if nTD is, - 7, N=6 - 15, N=7 - 31, N=8 - 63, N=9 - 127, N=10 - 255, N=11 For FS ISOC, if nTD is, - 1, N=4 - 3, N=5 - 7, N=6 - 15, N=7 - 31, N=8 - 63, N=9 \\[N-1:3\\]: Current Transfer Desc(CTD) CTD for isochronous is based on the current frame/(micro)frame value. Need to be set to zero by application. Reset: (N+1:3)'h0 \\[2:0\\]: Reserved"]
    #[inline(always)]
    pub fn dmaaddr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - In Buffer DMA Mode: \\[31:0\\]: DMA Address (DMAAddr) This field holds the start address in the external memory from which the data for the endpoint must be fetched or to which it must be stored. This register is incremented on every AHB transaction. Reset: X if not programmed as the register is in SPRAM. In Scatter-Gather DMA (DescDMA) Mode for Non-Isochronous: \\[31:9\\]: DMA Address (DMAAddr) The start address must be 512-bytes aligned. This field holds the start address of the 512 bytes page. The first descriptor in the list should be located in this address. The first descriptor may be or may not be ready. The core starts processing the list from the CTD value. \\[8:3\\]: Current Transfer Desc(CTD) This value is in terms of number of descriptors. The values can be from 0 to 63. - 0 - 1 descriptor. - 63 - 64 descriptors. This field indicates the current descriptor processed in the list. This field is updated both by application and the core. For example, if the application enables the channel after programming CTD=5, then the core will start processing the sixth descriptor. The address is obtained by adding a value of (8bytes*5=) 40(decimal) to DMAAddr. Reset: 6'h0 \\[2:0\\]: Reserved In Scatter-Gather DMA (DescDMA) Mode for Isochronous: \\[31:N\\]: DMA Address (DMAAddr) The start address must be 512-bytes aligned. This field holds the address of the 2*(nTD+1) bytes of locations in which the isochronous descriptors are present where N is based on nTD as follows: - \\[31:N\\]: Base Address - \\[N-1:3\\]: Offset - \\[2:0\\]: 000 For HS ISOC, if nTD is, - 7, N=6 - 15, N=7 - 31, N=8 - 63, N=9 - 127, N=10 - 255, N=11 For FS ISOC, if nTD is, - 1, N=4 - 3, N=5 - 7, N=6 - 15, N=7 - 31, N=8 - 63, N=9 \\[N-1:3\\]: Current Transfer Desc(CTD) CTD for isochronous is based on the current frame/(micro)frame value. Need to be set to zero by application. Reset: (N+1:3)'h0 \\[2:0\\]: Reserved"]
    #[inline(always)]
    pub fn dmaaddr(&mut self) -> crate::FieldWriter<'_, HCDMA1_SPEC, 32, u32> {
        <crate::FieldWriter<'_, HCDMA1_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`HCDMA1` register"]
pub struct HCDMA1_SPEC;
unsafe impl crate::RegisterSpec for HCDMA1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
