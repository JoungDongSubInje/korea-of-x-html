use maud::{ html};
use x_post::*;

#[derive(Debug)]
pub struct Gui;
impl Gui{
    pub fn new() -> Self{
        Self { }
    }
    pub fn get_data(&self) -> (usize, String) {
        // @TODO borrowing and clone
        (1_usize, String::from("hi"))
    }
}

#[derive(Debug, PartialEq)]
pub struct Html{
    gui_line_number: usize, 
    gui_body: String,
}

impl Html{
    pub fn new(gui_line_number: usize, gui_body: String) -> Self{
        Self { gui_line_number, gui_body } 
    }

    pub fn to_html(gui: &Gui, urls: &Vec<Url>) -> Vec<Box<Html>> {
        let mut v_html: Vec<Box<Html>>= Vec::new();
        {
            let gui_data= Gui.get_data();
            {
                let gui_line_number: usize= gui_data.0; 
                let gui_body: String= gui_data.1;
                let html= Html::new(gui_line_number, gui_body);
                
                v_html.push(Box::from(html));
            }
        }

        v_html
    }
}


pub trait ToFormat{
    fn from_v_to_html(v_markdown: Vec<MarkDown>, posts: XPostingList) -> Vec<MarkDown> ;
}
pub struct MarkDown{
    markup: maud::PreEscaped<String>,
}
impl MarkDown {
    pub fn new(markup: maud::PreEscaped<String>) -> Self{
        Self { markup }
    }
}

impl ToFormat for MarkDown{
    fn from_v_to_html(mut v_markdown: Vec<MarkDown>, posts: x_post::XPostingList) -> Vec<MarkDown> {
        let posts=
        for post in {

            // from Url struct to html markup on Html 
            let link= Url::get_url(&post.url); 
            let markup: maud::PreEscaped<String>= html!{
                a href=(link) { "x_post" }
            };

            let markdown= MarkDown::new(markup);
            
            v_markdown.push(markdown);
        }

        v_markdown
    }
}

fn main(){
    let str_url= "/jds_invoker/123456789";
    let x_post= XPosting::new(str_url);

    // Box<Vec<XPostingList>>    
    let mut x_posts= XPostingList::new();
    x_posts.add_x_post(x_post.unwrap());

    // tansfer html struct
    let mut v_markdown: Vec<MarkDown>= Vec::new();
    let html_posts: Vec<MarkDown>= MarkDown::from_v_to_html(v_markdown, x_posts);
}
