#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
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
    #[doc = "0x08 - NA"]
    #[inline(always)]
    pub const fn command_buf_port(self) -> COMMAND_BUF_PORT {
        unsafe { <COMMAND_BUF_PORT>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - NA"]
    #[inline(always)]
    pub const fn response_buf_port(self) -> RESPONSE_BUF_PORT {
        unsafe { <RESPONSE_BUF_PORT>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - NA"]
    #[inline(always)]
    pub const fn rx_data_port(self) -> RX_DATA_PORT {
        unsafe { <RX_DATA_PORT>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - NA"]
    #[inline(always)]
    pub const fn tx_data_port(self) -> TX_DATA_PORT {
        unsafe { <TX_DATA_PORT>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - In-Band Interrupt Buffer Status/Data Register. When receiving an IBI, IBI_PORT is used to both: Read the IBI Status Read the IBI Data(which is raw/opaque data)"]
    #[inline(always)]
    pub const fn ibi_status_buf(self) -> IBI_STATUS_BUF {
        unsafe { <IBI_STATUS_BUF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x40 - NA"]
    #[inline(always)]
    pub const fn ibi_data_buf(self) -> IBI_DATA_BUF {
        unsafe { <IBI_DATA_BUF>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0xc0 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table1_loc(self) -> DEV_ADDR_TABLE1_LOC {
        unsafe { <DEV_ADDR_TABLE1_LOC>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table2_loc(self) -> DEV_ADDR_TABLE2_LOC {
        unsafe { <DEV_ADDR_TABLE2_LOC>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table3_loc(self) -> DEV_ADDR_TABLE3_LOC {
        unsafe { <DEV_ADDR_TABLE3_LOC>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - NA"]
    #[inline(always)]
    pub const fn dev_addr_table4_loc(self) -> DEV_ADDR_TABLE4_LOC {
        unsafe { <DEV_ADDR_TABLE4_LOC>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table5_loc(self) -> DEV_ADDR_TABLE5_LOC {
        unsafe { <DEV_ADDR_TABLE5_LOC>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table6_loc(self) -> DEV_ADDR_TABLE6_LOC {
        unsafe { <DEV_ADDR_TABLE6_LOC>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table7_loc(self) -> DEV_ADDR_TABLE7_LOC {
        unsafe { <DEV_ADDR_TABLE7_LOC>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - NA"]
    #[inline(always)]
    pub const fn dev_addr_table8_loc(self) -> DEV_ADDR_TABLE8_LOC {
        unsafe { <DEV_ADDR_TABLE8_LOC>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table9_loc(self) -> DEV_ADDR_TABLE9_LOC {
        unsafe { <DEV_ADDR_TABLE9_LOC>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table10_loc(self) -> DEV_ADDR_TABLE10_LOC {
        unsafe { <DEV_ADDR_TABLE10_LOC>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - NA"]
    #[inline(always)]
    pub const fn dev_addr_table11_loc(self) -> DEV_ADDR_TABLE11_LOC {
        unsafe { <DEV_ADDR_TABLE11_LOC>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - NA"]
    #[inline(always)]
    pub const fn dev_addr_table12_loc(self) -> DEV_ADDR_TABLE12_LOC {
        unsafe { <DEV_ADDR_TABLE12_LOC>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0x100 - NA"]
    #[inline(always)]
    pub const fn dev_char_table1_loc1(self) -> DEV_CHAR_TABLE1_LOC1 {
        unsafe { <DEV_CHAR_TABLE1_LOC1>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - NA"]
    #[inline(always)]
    pub const fn dev_char_table1_loc2(self) -> DEV_CHAR_TABLE1_LOC2 {
        unsafe { <DEV_CHAR_TABLE1_LOC2>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - NA"]
    #[inline(always)]
    pub const fn dev_char_table1_loc3(self) -> DEV_CHAR_TABLE1_LOC3 {
        unsafe { <DEV_CHAR_TABLE1_LOC3>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - NA"]
    #[inline(always)]
    pub const fn dev_char_table1_loc4(self) -> DEV_CHAR_TABLE1_LOC4 {
        unsafe { <DEV_CHAR_TABLE1_LOC4>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - NA"]
    #[inline(always)]
    pub const fn dev_char_table2_loc1(self) -> DEV_CHAR_TABLE2_LOC1 {
        unsafe { <DEV_CHAR_TABLE2_LOC1>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - NA"]
    #[inline(always)]
    pub const fn dev_char_table2_loc2(self) -> DEV_CHAR_TABLE2_LOC2 {
        unsafe { <DEV_CHAR_TABLE2_LOC2>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - NA"]
    #[inline(always)]
    pub const fn dev_char_table2_loc3(self) -> DEV_CHAR_TABLE2_LOC3 {
        unsafe { <DEV_CHAR_TABLE2_LOC3>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - NA"]
    #[inline(always)]
    pub const fn dev_char_table2_loc4(self) -> DEV_CHAR_TABLE2_LOC4 {
        unsafe { <DEV_CHAR_TABLE2_LOC4>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - NA"]
    #[inline(always)]
    pub const fn dev_char_table3_loc1(self) -> DEV_CHAR_TABLE3_LOC1 {
        unsafe { <DEV_CHAR_TABLE3_LOC1>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - NA"]
    #[inline(always)]
    pub const fn dev_char_table3_loc2(self) -> DEV_CHAR_TABLE3_LOC2 {
        unsafe { <DEV_CHAR_TABLE3_LOC2>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - NA"]
    #[inline(always)]
    pub const fn dev_char_table3_loc3(self) -> DEV_CHAR_TABLE3_LOC3 {
        unsafe { <DEV_CHAR_TABLE3_LOC3>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - NA"]
    #[inline(always)]
    pub const fn dev_char_table3_loc4(self) -> DEV_CHAR_TABLE3_LOC4 {
        unsafe { <DEV_CHAR_TABLE3_LOC4>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - NA"]
    #[inline(always)]
    pub const fn dev_char_table4_loc1(self) -> DEV_CHAR_TABLE4_LOC1 {
        unsafe { <DEV_CHAR_TABLE4_LOC1>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - NA"]
    #[inline(always)]
    pub const fn dev_char_table4_loc2(self) -> DEV_CHAR_TABLE4_LOC2 {
        unsafe { <DEV_CHAR_TABLE4_LOC2>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - NA"]
    #[inline(always)]
    pub const fn dev_char_table4_loc3(self) -> DEV_CHAR_TABLE4_LOC3 {
        unsafe { <DEV_CHAR_TABLE4_LOC3>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - NA"]
    #[inline(always)]
    pub const fn dev_char_table4_loc4(self) -> DEV_CHAR_TABLE4_LOC4 {
        unsafe { <DEV_CHAR_TABLE4_LOC4>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - NA"]
    #[inline(always)]
    pub const fn dev_char_table5_loc1(self) -> DEV_CHAR_TABLE5_LOC1 {
        unsafe { <DEV_CHAR_TABLE5_LOC1>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - NA"]
    #[inline(always)]
    pub const fn dev_char_table5_loc2(self) -> DEV_CHAR_TABLE5_LOC2 {
        unsafe { <DEV_CHAR_TABLE5_LOC2>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - NA"]
    #[inline(always)]
    pub const fn dev_char_table5_loc3(self) -> DEV_CHAR_TABLE5_LOC3 {
        unsafe { <DEV_CHAR_TABLE5_LOC3>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - NA"]
    #[inline(always)]
    pub const fn dev_char_table5_loc4(self) -> DEV_CHAR_TABLE5_LOC4 {
        unsafe { <DEV_CHAR_TABLE5_LOC4>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - NA"]
    #[inline(always)]
    pub const fn dev_char_table6_loc1(self) -> DEV_CHAR_TABLE6_LOC1 {
        unsafe { <DEV_CHAR_TABLE6_LOC1>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - NA"]
    #[inline(always)]
    pub const fn dev_char_table6_loc2(self) -> DEV_CHAR_TABLE6_LOC2 {
        unsafe { <DEV_CHAR_TABLE6_LOC2>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - NA"]
    #[inline(always)]
    pub const fn dev_char_table6_loc3(self) -> DEV_CHAR_TABLE6_LOC3 {
        unsafe { <DEV_CHAR_TABLE6_LOC3>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - NA"]
    #[inline(always)]
    pub const fn dev_char_table6_loc4(self) -> DEV_CHAR_TABLE6_LOC4 {
        unsafe { <DEV_CHAR_TABLE6_LOC4>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - NA"]
    #[inline(always)]
    pub const fn dev_char_table7_loc1(self) -> DEV_CHAR_TABLE7_LOC1 {
        unsafe { <DEV_CHAR_TABLE7_LOC1>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - NA"]
    #[inline(always)]
    pub const fn dev_char_table7_loc2(self) -> DEV_CHAR_TABLE7_LOC2 {
        unsafe { <DEV_CHAR_TABLE7_LOC2>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - NA"]
    #[inline(always)]
    pub const fn dev_char_table7_loc3(self) -> DEV_CHAR_TABLE7_LOC3 {
        unsafe { <DEV_CHAR_TABLE7_LOC3>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - NA"]
    #[inline(always)]
    pub const fn dev_char_table7_loc4(self) -> DEV_CHAR_TABLE7_LOC4 {
        unsafe { <DEV_CHAR_TABLE7_LOC4>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - NA"]
    #[inline(always)]
    pub const fn dev_char_table8_loc1(self) -> DEV_CHAR_TABLE8_LOC1 {
        unsafe { <DEV_CHAR_TABLE8_LOC1>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - NA"]
    #[inline(always)]
    pub const fn dev_char_table8_loc2(self) -> DEV_CHAR_TABLE8_LOC2 {
        unsafe { <DEV_CHAR_TABLE8_LOC2>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - NA"]
    #[inline(always)]
    pub const fn dev_char_table8_loc3(self) -> DEV_CHAR_TABLE8_LOC3 {
        unsafe { <DEV_CHAR_TABLE8_LOC3>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - NA"]
    #[inline(always)]
    pub const fn dev_char_table8_loc4(self) -> DEV_CHAR_TABLE8_LOC4 {
        unsafe { <DEV_CHAR_TABLE8_LOC4>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - NA"]
    #[inline(always)]
    pub const fn dev_char_table9_loc1(self) -> DEV_CHAR_TABLE9_LOC1 {
        unsafe { <DEV_CHAR_TABLE9_LOC1>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - NA"]
    #[inline(always)]
    pub const fn dev_char_table9_loc2(self) -> DEV_CHAR_TABLE9_LOC2 {
        unsafe { <DEV_CHAR_TABLE9_LOC2>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - NA"]
    #[inline(always)]
    pub const fn dev_char_table9_loc3(self) -> DEV_CHAR_TABLE9_LOC3 {
        unsafe { <DEV_CHAR_TABLE9_LOC3>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - NA"]
    #[inline(always)]
    pub const fn dev_char_table9_loc4(self) -> DEV_CHAR_TABLE9_LOC4 {
        unsafe { <DEV_CHAR_TABLE9_LOC4>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - NA"]
    #[inline(always)]
    pub const fn dev_char_table10_loc1(self) -> DEV_CHAR_TABLE10_LOC1 {
        unsafe { <DEV_CHAR_TABLE10_LOC1>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - NA"]
    #[inline(always)]
    pub const fn dev_char_table10_loc2(self) -> DEV_CHAR_TABLE10_LOC2 {
        unsafe { <DEV_CHAR_TABLE10_LOC2>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - NA"]
    #[inline(always)]
    pub const fn dev_char_table10_loc3(self) -> DEV_CHAR_TABLE10_LOC3 {
        unsafe { <DEV_CHAR_TABLE10_LOC3>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - NA"]
    #[inline(always)]
    pub const fn dev_char_table10_loc4(self) -> DEV_CHAR_TABLE10_LOC4 {
        unsafe { <DEV_CHAR_TABLE10_LOC4>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - NA"]
    #[inline(always)]
    pub const fn dev_char_table11_loc1(self) -> DEV_CHAR_TABLE11_LOC1 {
        unsafe { <DEV_CHAR_TABLE11_LOC1>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - NA"]
    #[inline(always)]
    pub const fn dev_char_table11_loc2(self) -> DEV_CHAR_TABLE11_LOC2 {
        unsafe { <DEV_CHAR_TABLE11_LOC2>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - NA"]
    #[inline(always)]
    pub const fn dev_char_table11_loc3(self) -> DEV_CHAR_TABLE11_LOC3 {
        unsafe { <DEV_CHAR_TABLE11_LOC3>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - NA"]
    #[inline(always)]
    pub const fn dev_char_table11_loc4(self) -> DEV_CHAR_TABLE11_LOC4 {
        unsafe { <DEV_CHAR_TABLE11_LOC4>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - NA"]
    #[inline(always)]
    pub const fn dev_char_table12_loc1(self) -> DEV_CHAR_TABLE12_LOC1 {
        unsafe { <DEV_CHAR_TABLE12_LOC1>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - NA"]
    #[inline(always)]
    pub const fn dev_char_table12_loc2(self) -> DEV_CHAR_TABLE12_LOC2 {
        unsafe { <DEV_CHAR_TABLE12_LOC2>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - NA"]
    #[inline(always)]
    pub const fn dev_char_table12_loc3(self) -> DEV_CHAR_TABLE12_LOC3 {
        unsafe { <DEV_CHAR_TABLE12_LOC3>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - NA"]
    #[inline(always)]
    pub const fn dev_char_table12_loc4(self) -> DEV_CHAR_TABLE12_LOC4 {
        unsafe { <DEV_CHAR_TABLE12_LOC4>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
}
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](command_buf_port::R), [`W`](command_buf_port::W)."]
pub type COMMAND_BUF_PORT = crate::Reg<command_buf_port::COMMAND_BUF_PORT_SPEC>;
#[doc = "NA"]
pub mod command_buf_port;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](response_buf_port::R)."]
pub type RESPONSE_BUF_PORT = crate::Reg<response_buf_port::RESPONSE_BUF_PORT_SPEC>;
#[doc = "NA"]
pub mod response_buf_port;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](rx_data_port::R)."]
pub type RX_DATA_PORT = crate::Reg<rx_data_port::RX_DATA_PORT_SPEC>;
#[doc = "NA"]
pub mod rx_data_port;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](tx_data_port::R), [`W`](tx_data_port::W)."]
pub type TX_DATA_PORT = crate::Reg<tx_data_port::TX_DATA_PORT_SPEC>;
#[doc = "NA"]
pub mod tx_data_port;
#[doc = "In-Band Interrupt Buffer Status/Data Register. When receiving an IBI, IBI_PORT is used to both: Read the IBI Status Read the IBI Data(which is raw/opaque data)\n\nRead-only, reset value `0`. Fields: [`R`](ibi_status_buf::R)."]
pub type IBI_STATUS_BUF = crate::Reg<ibi_status_buf::IBI_STATUS_BUF_SPEC>;
#[doc = "In-Band Interrupt Buffer Status/Data Register. When receiving an IBI, IBI_PORT is used to both: Read the IBI Status Read the IBI Data(which is raw/opaque data)"]
pub mod ibi_status_buf;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](ibi_data_buf::R)."]
pub type IBI_DATA_BUF = crate::Reg<ibi_data_buf::IBI_DATA_BUF_SPEC>;
#[doc = "NA"]
pub mod ibi_data_buf;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table1_loc::R), [`W`](dev_addr_table1_loc::W)."]
pub type DEV_ADDR_TABLE1_LOC = crate::Reg<dev_addr_table1_loc::DEV_ADDR_TABLE1_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table1_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table2_loc::R), [`W`](dev_addr_table2_loc::W)."]
pub type DEV_ADDR_TABLE2_LOC = crate::Reg<dev_addr_table2_loc::DEV_ADDR_TABLE2_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table2_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table3_loc::R), [`W`](dev_addr_table3_loc::W)."]
pub type DEV_ADDR_TABLE3_LOC = crate::Reg<dev_addr_table3_loc::DEV_ADDR_TABLE3_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table3_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table4_loc::R), [`W`](dev_addr_table4_loc::W)."]
pub type DEV_ADDR_TABLE4_LOC = crate::Reg<dev_addr_table4_loc::DEV_ADDR_TABLE4_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table4_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table5_loc::R), [`W`](dev_addr_table5_loc::W)."]
pub type DEV_ADDR_TABLE5_LOC = crate::Reg<dev_addr_table5_loc::DEV_ADDR_TABLE5_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table5_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table6_loc::R), [`W`](dev_addr_table6_loc::W)."]
pub type DEV_ADDR_TABLE6_LOC = crate::Reg<dev_addr_table6_loc::DEV_ADDR_TABLE6_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table6_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table7_loc::R), [`W`](dev_addr_table7_loc::W)."]
pub type DEV_ADDR_TABLE7_LOC = crate::Reg<dev_addr_table7_loc::DEV_ADDR_TABLE7_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table7_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table8_loc::R), [`W`](dev_addr_table8_loc::W)."]
pub type DEV_ADDR_TABLE8_LOC = crate::Reg<dev_addr_table8_loc::DEV_ADDR_TABLE8_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table8_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table9_loc::R), [`W`](dev_addr_table9_loc::W)."]
pub type DEV_ADDR_TABLE9_LOC = crate::Reg<dev_addr_table9_loc::DEV_ADDR_TABLE9_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table9_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table10_loc::R), [`W`](dev_addr_table10_loc::W)."]
pub type DEV_ADDR_TABLE10_LOC = crate::Reg<dev_addr_table10_loc::DEV_ADDR_TABLE10_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table10_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table11_loc::R), [`W`](dev_addr_table11_loc::W)."]
pub type DEV_ADDR_TABLE11_LOC = crate::Reg<dev_addr_table11_loc::DEV_ADDR_TABLE11_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table11_loc;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dev_addr_table12_loc::R), [`W`](dev_addr_table12_loc::W)."]
pub type DEV_ADDR_TABLE12_LOC = crate::Reg<dev_addr_table12_loc::DEV_ADDR_TABLE12_LOC_SPEC>;
#[doc = "NA"]
pub mod dev_addr_table12_loc;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table1_loc1::R)."]
pub type DEV_CHAR_TABLE1_LOC1 = crate::Reg<dev_char_table1_loc1::DEV_CHAR_TABLE1_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table1_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table1_loc2::R)."]
pub type DEV_CHAR_TABLE1_LOC2 = crate::Reg<dev_char_table1_loc2::DEV_CHAR_TABLE1_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table1_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table1_loc3::R)."]
pub type DEV_CHAR_TABLE1_LOC3 = crate::Reg<dev_char_table1_loc3::DEV_CHAR_TABLE1_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table1_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table1_loc4::R)."]
pub type DEV_CHAR_TABLE1_LOC4 = crate::Reg<dev_char_table1_loc4::DEV_CHAR_TABLE1_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table1_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table2_loc1::R)."]
pub type DEV_CHAR_TABLE2_LOC1 = crate::Reg<dev_char_table2_loc1::DEV_CHAR_TABLE2_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table2_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table2_loc2::R)."]
pub type DEV_CHAR_TABLE2_LOC2 = crate::Reg<dev_char_table2_loc2::DEV_CHAR_TABLE2_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table2_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table2_loc3::R)."]
pub type DEV_CHAR_TABLE2_LOC3 = crate::Reg<dev_char_table2_loc3::DEV_CHAR_TABLE2_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table2_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table2_loc4::R)."]
pub type DEV_CHAR_TABLE2_LOC4 = crate::Reg<dev_char_table2_loc4::DEV_CHAR_TABLE2_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table2_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table3_loc1::R)."]
pub type DEV_CHAR_TABLE3_LOC1 = crate::Reg<dev_char_table3_loc1::DEV_CHAR_TABLE3_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table3_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table3_loc2::R)."]
pub type DEV_CHAR_TABLE3_LOC2 = crate::Reg<dev_char_table3_loc2::DEV_CHAR_TABLE3_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table3_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table3_loc3::R)."]
pub type DEV_CHAR_TABLE3_LOC3 = crate::Reg<dev_char_table3_loc3::DEV_CHAR_TABLE3_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table3_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table3_loc4::R)."]
pub type DEV_CHAR_TABLE3_LOC4 = crate::Reg<dev_char_table3_loc4::DEV_CHAR_TABLE3_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table3_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table4_loc1::R)."]
pub type DEV_CHAR_TABLE4_LOC1 = crate::Reg<dev_char_table4_loc1::DEV_CHAR_TABLE4_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table4_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table4_loc2::R)."]
pub type DEV_CHAR_TABLE4_LOC2 = crate::Reg<dev_char_table4_loc2::DEV_CHAR_TABLE4_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table4_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table4_loc3::R)."]
pub type DEV_CHAR_TABLE4_LOC3 = crate::Reg<dev_char_table4_loc3::DEV_CHAR_TABLE4_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table4_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table4_loc4::R)."]
pub type DEV_CHAR_TABLE4_LOC4 = crate::Reg<dev_char_table4_loc4::DEV_CHAR_TABLE4_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table4_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table5_loc1::R)."]
pub type DEV_CHAR_TABLE5_LOC1 = crate::Reg<dev_char_table5_loc1::DEV_CHAR_TABLE5_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table5_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table5_loc2::R)."]
pub type DEV_CHAR_TABLE5_LOC2 = crate::Reg<dev_char_table5_loc2::DEV_CHAR_TABLE5_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table5_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table5_loc3::R)."]
pub type DEV_CHAR_TABLE5_LOC3 = crate::Reg<dev_char_table5_loc3::DEV_CHAR_TABLE5_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table5_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table5_loc4::R)."]
pub type DEV_CHAR_TABLE5_LOC4 = crate::Reg<dev_char_table5_loc4::DEV_CHAR_TABLE5_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table5_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table6_loc1::R)."]
pub type DEV_CHAR_TABLE6_LOC1 = crate::Reg<dev_char_table6_loc1::DEV_CHAR_TABLE6_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table6_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table6_loc2::R)."]
pub type DEV_CHAR_TABLE6_LOC2 = crate::Reg<dev_char_table6_loc2::DEV_CHAR_TABLE6_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table6_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table6_loc3::R)."]
pub type DEV_CHAR_TABLE6_LOC3 = crate::Reg<dev_char_table6_loc3::DEV_CHAR_TABLE6_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table6_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table6_loc4::R)."]
pub type DEV_CHAR_TABLE6_LOC4 = crate::Reg<dev_char_table6_loc4::DEV_CHAR_TABLE6_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table6_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table7_loc1::R)."]
pub type DEV_CHAR_TABLE7_LOC1 = crate::Reg<dev_char_table7_loc1::DEV_CHAR_TABLE7_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table7_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table7_loc2::R)."]
pub type DEV_CHAR_TABLE7_LOC2 = crate::Reg<dev_char_table7_loc2::DEV_CHAR_TABLE7_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table7_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table7_loc3::R)."]
pub type DEV_CHAR_TABLE7_LOC3 = crate::Reg<dev_char_table7_loc3::DEV_CHAR_TABLE7_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table7_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table7_loc4::R)."]
pub type DEV_CHAR_TABLE7_LOC4 = crate::Reg<dev_char_table7_loc4::DEV_CHAR_TABLE7_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table7_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table8_loc1::R)."]
pub type DEV_CHAR_TABLE8_LOC1 = crate::Reg<dev_char_table8_loc1::DEV_CHAR_TABLE8_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table8_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table8_loc2::R)."]
pub type DEV_CHAR_TABLE8_LOC2 = crate::Reg<dev_char_table8_loc2::DEV_CHAR_TABLE8_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table8_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table8_loc3::R)."]
pub type DEV_CHAR_TABLE8_LOC3 = crate::Reg<dev_char_table8_loc3::DEV_CHAR_TABLE8_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table8_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table8_loc4::R)."]
pub type DEV_CHAR_TABLE8_LOC4 = crate::Reg<dev_char_table8_loc4::DEV_CHAR_TABLE8_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table8_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table9_loc1::R)."]
pub type DEV_CHAR_TABLE9_LOC1 = crate::Reg<dev_char_table9_loc1::DEV_CHAR_TABLE9_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table9_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table9_loc2::R)."]
pub type DEV_CHAR_TABLE9_LOC2 = crate::Reg<dev_char_table9_loc2::DEV_CHAR_TABLE9_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table9_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table9_loc3::R)."]
pub type DEV_CHAR_TABLE9_LOC3 = crate::Reg<dev_char_table9_loc3::DEV_CHAR_TABLE9_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table9_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table9_loc4::R)."]
pub type DEV_CHAR_TABLE9_LOC4 = crate::Reg<dev_char_table9_loc4::DEV_CHAR_TABLE9_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table9_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table10_loc1::R)."]
pub type DEV_CHAR_TABLE10_LOC1 = crate::Reg<dev_char_table10_loc1::DEV_CHAR_TABLE10_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table10_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table10_loc2::R)."]
pub type DEV_CHAR_TABLE10_LOC2 = crate::Reg<dev_char_table10_loc2::DEV_CHAR_TABLE10_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table10_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table10_loc3::R)."]
pub type DEV_CHAR_TABLE10_LOC3 = crate::Reg<dev_char_table10_loc3::DEV_CHAR_TABLE10_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table10_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table10_loc4::R)."]
pub type DEV_CHAR_TABLE10_LOC4 = crate::Reg<dev_char_table10_loc4::DEV_CHAR_TABLE10_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table10_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table11_loc1::R)."]
pub type DEV_CHAR_TABLE11_LOC1 = crate::Reg<dev_char_table11_loc1::DEV_CHAR_TABLE11_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table11_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table11_loc2::R)."]
pub type DEV_CHAR_TABLE11_LOC2 = crate::Reg<dev_char_table11_loc2::DEV_CHAR_TABLE11_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table11_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table11_loc3::R)."]
pub type DEV_CHAR_TABLE11_LOC3 = crate::Reg<dev_char_table11_loc3::DEV_CHAR_TABLE11_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table11_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table11_loc4::R)."]
pub type DEV_CHAR_TABLE11_LOC4 = crate::Reg<dev_char_table11_loc4::DEV_CHAR_TABLE11_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table11_loc4;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table12_loc1::R)."]
pub type DEV_CHAR_TABLE12_LOC1 = crate::Reg<dev_char_table12_loc1::DEV_CHAR_TABLE12_LOC1_SPEC>;
#[doc = "NA"]
pub mod dev_char_table12_loc1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table12_loc2::R)."]
pub type DEV_CHAR_TABLE12_LOC2 = crate::Reg<dev_char_table12_loc2::DEV_CHAR_TABLE12_LOC2_SPEC>;
#[doc = "NA"]
pub mod dev_char_table12_loc2;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table12_loc3::R)."]
pub type DEV_CHAR_TABLE12_LOC3 = crate::Reg<dev_char_table12_loc3::DEV_CHAR_TABLE12_LOC3_SPEC>;
#[doc = "NA"]
pub mod dev_char_table12_loc3;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dev_char_table12_loc4::R)."]
pub type DEV_CHAR_TABLE12_LOC4 = crate::Reg<dev_char_table12_loc4::DEV_CHAR_TABLE12_LOC4_SPEC>;
#[doc = "NA"]
pub mod dev_char_table12_loc4;
