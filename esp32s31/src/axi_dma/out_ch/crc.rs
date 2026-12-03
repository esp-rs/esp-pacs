#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CRC, containing OUT_CRC_INIT_DATA, TX_CRC_WIDTH, OUT_CRC_CLEAR, OUT_CRC_FINAL_RESULT, TX_CRC_EN_WR_DATA, TX_CRC_EN_ADDR, TX_CRC_DATA_EN_WR_DATA, TX_CRC_DATA_EN_ADDR"]
pub struct CRC {
    ptr: *mut u8,
}
unsafe impl Send for CRC {}
unsafe impl crate::FromPtr for CRC {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CRC {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - This register is used to config ch0 crc initial data(max 32 bit)"]
    #[inline(always)]
    pub const fn out_crc_init_data(self) -> OUT_CRC_INIT_DATA {
        unsafe { <OUT_CRC_INIT_DATA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - This register is used to confiig tx ch0 crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
    #[inline(always)]
    pub const fn tx_crc_width(self) -> TX_CRC_WIDTH {
        unsafe { <TX_CRC_WIDTH>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - This register is used to clear ch0 crc result"]
    #[inline(always)]
    pub const fn out_crc_clear(self) -> OUT_CRC_CLEAR {
        unsafe { <OUT_CRC_CLEAR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - This register is used to store ch0 crc result"]
    #[inline(always)]
    pub const fn out_crc_final_result(self) -> OUT_CRC_FINAL_RESULT {
        unsafe { <OUT_CRC_FINAL_RESULT>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - This resister is used to config ch0 crc en for every bit"]
    #[inline(always)]
    pub const fn tx_crc_en_wr_data(self) -> TX_CRC_EN_WR_DATA {
        unsafe { <TX_CRC_EN_WR_DATA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - This register is used to config ch0 crc en addr"]
    #[inline(always)]
    pub const fn tx_crc_en_addr(self) -> TX_CRC_EN_ADDR {
        unsafe { <TX_CRC_EN_ADDR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - This register is used to config crc data_8bit en"]
    #[inline(always)]
    pub const fn tx_crc_data_en_wr_data(self) -> TX_CRC_DATA_EN_WR_DATA {
        unsafe { <TX_CRC_DATA_EN_WR_DATA>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - This register is used to config addr of crc data_8bit en"]
    #[inline(always)]
    pub const fn tx_crc_data_en_addr(self) -> TX_CRC_DATA_EN_ADDR {
        unsafe { <TX_CRC_DATA_EN_ADDR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
}
#[doc = "This register is used to config ch0 crc initial data(max 32 bit)\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](out_crc_init_data::R), [`W`](out_crc_init_data::W)."]
pub type OUT_CRC_INIT_DATA = crate::Reg<out_crc_init_data::OUT_CRC_INIT_DATA_SPEC>;
#[doc = "This register is used to config ch0 crc initial data(max 32 bit)"]
pub mod out_crc_init_data;
#[doc = "This register is used to confiig tx ch0 crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_width::R), [`W`](tx_crc_width::W)."]
pub type TX_CRC_WIDTH = crate::Reg<tx_crc_width::TX_CRC_WIDTH_SPEC>;
#[doc = "This register is used to confiig tx ch0 crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
pub mod tx_crc_width;
#[doc = "This register is used to clear ch0 crc result\n\nRead-write, reset value `0`. Fields: [`R`](out_crc_clear::R), [`W`](out_crc_clear::W)."]
pub type OUT_CRC_CLEAR = crate::Reg<out_crc_clear::OUT_CRC_CLEAR_SPEC>;
#[doc = "This register is used to clear ch0 crc result"]
pub mod out_crc_clear;
#[doc = "This register is used to store ch0 crc result\n\nRead-only, reset value `0`. Fields: [`R`](out_crc_final_result::R)."]
pub type OUT_CRC_FINAL_RESULT = crate::Reg<out_crc_final_result::OUT_CRC_FINAL_RESULT_SPEC>;
#[doc = "This register is used to store ch0 crc result"]
pub mod out_crc_final_result;
#[doc = "This resister is used to config ch0 crc en for every bit\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_en_wr_data::R), [`W`](tx_crc_en_wr_data::W)."]
pub type TX_CRC_EN_WR_DATA = crate::Reg<tx_crc_en_wr_data::TX_CRC_EN_WR_DATA_SPEC>;
#[doc = "This resister is used to config ch0 crc en for every bit"]
pub mod tx_crc_en_wr_data;
#[doc = "This register is used to config ch0 crc en addr\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_en_addr::R), [`W`](tx_crc_en_addr::W)."]
pub type TX_CRC_EN_ADDR = crate::Reg<tx_crc_en_addr::TX_CRC_EN_ADDR_SPEC>;
#[doc = "This register is used to config ch0 crc en addr"]
pub mod tx_crc_en_addr;
#[doc = "This register is used to config crc data_8bit en\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_data_en_wr_data::R), [`W`](tx_crc_data_en_wr_data::W)."]
pub type TX_CRC_DATA_EN_WR_DATA = crate::Reg<tx_crc_data_en_wr_data::TX_CRC_DATA_EN_WR_DATA_SPEC>;
#[doc = "This register is used to config crc data_8bit en"]
pub mod tx_crc_data_en_wr_data;
#[doc = "This register is used to config addr of crc data_8bit en\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_data_en_addr::R), [`W`](tx_crc_data_en_addr::W)."]
pub type TX_CRC_DATA_EN_ADDR = crate::Reg<tx_crc_data_en_addr::TX_CRC_DATA_EN_ADDR_SPEC>;
#[doc = "This register is used to config addr of crc data_8bit en"]
pub mod tx_crc_data_en_addr;
